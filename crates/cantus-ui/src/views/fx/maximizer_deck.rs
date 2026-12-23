//! The summit's Bands module (`maximizer_summit.rs`): how many bands, how the crossovers are
//! made and their slope in its head; a module per band — its on and solo lamps, its
//! two-sided curve with the level now on it, what it takes now — with the splits between
//! them; and the selected band (its module's lit frame says which) large: its curve, where
//! the thresholds are dragged along the line, a side's slope for its ratio and its dashed
//! limit line for its range; where it listens (Stereo, Mid, Side); every number of the curve
//! in a well; Knee, Attack, Release and Gain.

use super::super::board::Map;
use super::super::controls::Pill;
use super::super::frame;
use super::super::host::FxHost;
use super::glass::{band_ink, BAND_NAMES};
use super::summit::{
    self, caps, choice_menu, enc_ui, fit_caps, foot, key_ui, sans, Enc, Grab, Role, Signed, BANDS,
};
use super::{key, State};
use crate::kit::cell::CellLook;
use crate::kit::color::{mix, with_alpha};
use crate::kit::hint::{self, Caps};
use crate::kit::skin::boards::CulmenInk;
use crate::kit::skin::Weight;
use crate::kit::text::Src;
use crate::kit::{with_brush, Brush, Fill, State as KitState, Style};
use cantus_dsp::culmen::{MaxSettings, FULL, MIN_GAP};
use cantus_dsp::multiplex::{self, Slope};
use egui::{pos2, Align2, Pos2, Rect, Sense};
use std::fmt::Write as _;

/// The curves' scale, dB, on both axes.
const LO: f32 = -60.0;
/// The modules: their top, height, and the gap between them.
const MOD_Y: f32 = 42.0;
const MOD_H: f32 = 86.0;
const GAP: f32 = 8.0;
/// The selected band's curve (x, y, w, h).
const CURVE: (f32, f32, f32, f32) = (BANDS.0 + 14.0, BANDS.1 + 166.0, 170.0, 140.0);

/// A module's width.
fn mod_w() -> f32 {
    (BANDS.2 - 22.0 - 3.0 * GAP) / 4.0
}

/// A module's rect on the board.
fn module(i: usize) -> (f32, f32, f32, f32) {
    let w = mod_w();
    (
        BANDS.0 + 11.0 + i as f32 * (w + GAP),
        BANDS.1 + MOD_Y,
        w,
        MOD_H,
    )
}

/// The band the editor shows: the selected one, or the full band when it is not in use.
pub(super) fn shown(st: &State, ms: &MaxSettings) -> usize {
    let b = st.selected.min(FULL);
    if ms.band_in_use(b) {
        b
    } else {
        FULL
    }
}

/// The Bands module: its head, the modules, the splits, the selected band's editor.
#[allow(clippy::too_many_arguments)]
pub(super) fn bands(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &CulmenInk,
    ms: &MaxSettings,
) {
    head(host, st, ui, s, m, p, ms);
    let sel = shown(st, ms);
    st.summit.now.band = sel;
    for i in 0..4 {
        band_module(host, st, ui, s, m, p, ms, i, i == sel);
    }
    splits(host, st, ui, s, m, p, ms);
    curve(host, st, ui, m, p, ms, sel);
    editor(host, st, ui, s, m, p, sel);
}

/// The head: 1 / 2 / 3 bands, the crossovers' way, the slope's four keys (dB/oct).
#[allow(clippy::too_many_arguments)]
fn head(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &CulmenInk,
    ms: &MaxSettings,
) {
    let (nx, ny, nw, _) = BANDS;
    let kx = nx + 104.0;
    const COUNTS: [(&str, &str); 3] = [
        ("1", "max.bands.1"),
        ("2", "max.bands.2"),
        ("3", "max.bands.3"),
    ];
    let mut picked = None;
    for (i, (word, name)) in COUNTS.iter().enumerate() {
        let on = ms.count == i + 1;
        let (r, clicked) = key_ui(
            ui,
            s,
            m,
            p,
            host,
            (kx + i as f32 * 30.0, ny + 8.0, 26.0, 24.0),
            Src::Str(word),
            on,
            Role::Choice("bands"),
            ui.id().with(("culmen-count", i)),
            frame::tr(name),
            frame::tr("fx.max.bands_tip"),
        );
        st.summit.hits.count[i] = r;
        if clicked && !on {
            picked = Some(i + 1);
        }
    }
    if let Some(n) = picked {
        host.set("bands", n as f32, None);
    }
    const MODES: [&str; 3] = ["max.xmode.0", "max.xmode.1", "max.xmode.2"];
    let words = |i: usize| crate::i18n::t(MODES[i.min(2)]);
    st.summit.hits.xmode = choice_menu(
        ui,
        s,
        m,
        p,
        host,
        (kx + 100.0, ny + 8.0, 116.0, 24.0),
        "xmode",
        &words,
        3,
        "fx.max.xmode_tip",
    );
    let sx0 = nx + nw - 16.0 - (4.0 * 24.0 + 3.0 * 2.0);
    with_brush(ui.painter(), |b| {
        sans(11.0, p.dim, Weight::Regular).put(
            b,
            s,
            m,
            (sx0 - 6.0, ny + 25.0),
            60.0,
            Align2::RIGHT_CENTER,
            Src::Key("face.culmen.db_oct"),
        );
    });
    const SLOPES: [&str; 4] = ["6", "12", "24", "48"];
    let now = Slope::ALL.iter().position(|x| *x == ms.slope).unwrap_or(2);
    let mut picked = None;
    for (i, word) in SLOPES.iter().enumerate() {
        let (r, clicked) = key_ui(
            ui,
            s,
            m,
            p,
            host,
            (sx0 + i as f32 * 26.0, ny + 8.0, 24.0, 24.0),
            Src::Str(word),
            i == now,
            Role::Choice("slope"),
            ui.id().with(("culmen-slope", i)),
            frame::tr("fx.max.slope"),
            frame::tr("face.culmen.slope_tip"),
        );
        st.summit.hits.slope[i] = r;
        if clicked && i != now {
            picked = Some(i);
        }
    }
    if let Some(i) = picked {
        host.set("slope", Slope::ALL[i].db(), None);
    }
}

/// The power sign (a ring open at the top, its stem in the gap) centred at `c`.
fn power(b: &mut Brush, c: Pos2, k: f32, color: egui::Color32) {
    let r = 4.6 * k;
    let gap = 40f32.to_radians();
    let top = -std::f32::consts::FRAC_PI_2;
    b.arc(
        c,
        r,
        top + gap,
        top + std::f32::consts::TAU - gap,
        1.5 * k,
        color,
        false,
    );
    b.segment(
        c + egui::vec2(0.0, -6.0 * k),
        c + egui::vec2(0.0, -0.5 * k),
        1.5 * k,
        color,
        false,
    );
}

/// A band's two-sided curve in `plot` (screen): in across, out up, −60 … 0 dB, the band's
/// real transfer and its gain; its level now a dot (`level` dB in, `dynamic` dB of the
/// band's gain on it), when sound has come.
#[allow(clippy::too_many_arguments)]
fn two_sided(
    b: &mut Brush,
    plot: Rect,
    bs: &multiplex::BandSettings,
    color: egui::Color32,
    width: f32,
    p: &CulmenInk,
    level: Option<(f32, f32)>,
    k: f32,
) {
    let pos = |i: f32, o: f32| {
        pos2(
            plot.left() + ((i - LO) / -LO).clamp(0.0, 1.0) * plot.width(),
            plot.bottom() - ((o - LO) / -LO).clamp(0.0, 1.0) * plot.height(),
        )
    };
    b.segment(pos(LO, LO), pos(0.0, 0.0), k, p.vgrid_hi, false);
    let mut pts = [Pos2::ZERO; 121];
    for (i, q) in pts.iter_mut().enumerate() {
        let l = LO + i as f32 * 0.5;
        *q = pos(l, multiplex::transfer_db(l, bs) + bs.gain_db);
    }
    b.polyline(&pts, width, color);
    if let Some((l, g)) = level.filter(|(l, _)| *l > LO) {
        let c = pos(l, l + g + bs.gain_db);
        b.circle(c, 3.6 * k, Fill::Solid(p.white));
        b.circle_stroke(c, 3.6 * k, 1.4 * k, color);
    }
}

/// One band's module: its glass (lit when selected), its name, its on and solo lamps, its
/// curve with the level now, what it takes now. A band not in use is an empty glass.
#[allow(clippy::too_many_arguments)]
fn band_module(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &CulmenInk,
    ms: &MaxSettings,
    i: usize,
    selected: bool,
) {
    let (x, y, w, h) = module(i);
    let k = m.k;
    let rect = m.r(x, y, w, h);
    let used = ms.band_in_use(i);
    let bs = ms.bands[i];
    let col = band_ink(p, i);
    st.summit.hits.modules[i] = rect;
    let resp = ui.interact(rect, ui.id().with(("culmen-module", i)), Sense::click());
    resp.widget_info(|| {
        egui::WidgetInfo::selected(
            egui::WidgetType::RadioButton,
            used,
            selected,
            frame::tr(BAND_NAMES[i]),
        )
    });
    if resp.clicked() && used {
        st.selected = i;
    }
    let hovered = resp.hovered() && used;
    let face = &mut st.summit;
    let gain_now = face.now.last.bands_db[i];
    let level = face.now.heard.then_some((face.now.levels[i], gain_now));
    let mut buf = std::mem::take(&mut face.buf);
    with_brush(ui.painter(), |b| {
        if selected {
            b.rrect_stroke(rect.expand(3.0 * k), 8.0 * k, k, with_alpha(p.acc, 0.35));
        }
        b.rrect(rect, 6.0 * k, Fill::Solid(p.vfd));
        let edge = if selected {
            p.acc
        } else if hovered {
            mix(p.edge, p.acc, 0.5)
        } else {
            p.edge
        };
        b.rrect_stroke(rect, 6.0 * k, if selected { 2.0 } else { 1.0 } * k, edge);
        let name_ink = if used { col } else { p.v_dim };
        fit_caps(
            b,
            s,
            m,
            11.5,
            name_ink,
            0.12,
            Weight::SemiBold,
            Src::Key(BAND_NAMES[i]),
            w - 56.0,
        )
        .put(
            b,
            s,
            m,
            (x + 10.0, y + 18.0),
            w - 54.0,
            Align2::LEFT_CENTER,
            Src::Key(BAND_NAMES[i]),
        );
        if !used {
            sans(11.0, p.v_dim, Weight::Regular).put(
                b,
                s,
                m,
                (x + w * 0.5, y + h * 0.5 + 10.0),
                w - 12.0,
                Align2::CENTER_CENTER,
                Src::Key("face.culmen.unused"),
            );
            return;
        }
        let plot = m.r(x + 12.0, y + 28.0, w - 24.0, h - 54.0);
        let ink = if bs.on { col } else { p.v_dim };
        two_sided(
            b,
            plot,
            &bs,
            ink,
            if selected { 1.8 } else { 1.5 } * k,
            p,
            level,
            k,
        );
        buf.clear();
        if bs.on {
            let _ = write!(buf, "{} dB", Signed(gain_now, 1));
        } else {
            buf.push_str(frame::tr("max.off"));
        }
        sans(12.0, p.v_ink, Weight::SemiBold).put(
            b,
            s,
            m,
            (x + w * 0.5, y + h - 9.0),
            w - 8.0,
            Align2::CENTER_CENTER,
            Src::Str(&buf),
        );
    });
    st.summit.buf = buf;
    if resp.hovered() {
        hint::set_text(
            ui.ctx(),
            frame::tr(BAND_NAMES[i]),
            frame::tr(if used {
                "face.culmen.module_tip"
            } else {
                "face.culmen.unused_tip"
            }),
            Caps::NONE,
        );
    }
    if !used {
        st.summit.hits.on[i] = Rect::NOTHING;
        st.summit.hits.solo[i] = Rect::NOTHING;
        return;
    }
    // The lamps on its head: on (the power sign) and solo (S); the full band has no solo —
    // it is the whole sound — so its S stays dark, takes no click and says why.
    for j in 0..2 {
        let field = if j == 0 { "on" } else { "solo" };
        let kr = (
            x + w - if j == 0 { 44.0 } else { 23.0 },
            y + 5.0,
            18.0,
            17.0,
        );
        let r = m.r(kr.0, kr.1, kr.2, kr.3);
        let real = !(j == 1 && i == FULL);
        let pkey = key(i, field);
        let on = real && host.spec().get(pkey) >= 0.5;
        let id = ui.id().with(("culmen-lamp", i, j));
        let resp = ui.interact(r, id, if real { Sense::click() } else { Sense::hover() });
        let name = frame::tr(if j == 0 { "fx.max.on" } else { "fx.max.solo" });
        resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, real, on, name));
        let kst = KitState::of(&resp, on);
        with_brush(ui.painter(), |b| {
            let g = if on { p.band_key_on } else { p.band_key };
            let g = if kst.hovered && real {
                mix(g, p.v_ink, 0.08)
            } else {
                g
            };
            b.rrect(r, 3.0 * k, Fill::Solid(g));
            b.rrect_stroke(r, 3.0 * k, k, p.vgrid_hi);
            let ink = if on { p.outc } else { p.v_dim };
            // The full band's S is the board's (dark, as an S at rest): its help says why
            // it does nothing.
            if j == 0 {
                power(b, m.p(kr.0 + 9.0, y + 14.0), k, ink);
            } else {
                sans(11.0, ink, Weight::SemiBold).put(
                    b,
                    s,
                    m,
                    (kr.0 + 9.0, y + 18.0),
                    16.0,
                    Align2::CENTER_CENTER,
                    Src::Key("face.culmen.s_key"),
                );
            }
            if kst.focused {
                crate::kit::focus_ring(b, r, 3.0 * k, s);
            }
        });
        if j == 0 {
            st.summit.hits.on[i] = r;
        } else {
            st.summit.hits.solo[i] = r;
        }
        if !real {
            if resp.hovered() {
                hint::set_text(
                    ui.ctx(),
                    name,
                    frame::tr("face.culmen.full_solo"),
                    Caps::NONE,
                );
            }
            continue;
        }
        let learnt = super::super::controls::stepped_offer(ui, s, host, pkey, name, &resp);
        if resp.hovered() {
            let tip = if j == 0 {
                "face.culmen.on_tip"
            } else {
                "face.culmen.solo_tip"
            };
            hint::set_text(ui.ctx(), name, frame::tr(tip), Caps::NONE);
        }
        if resp.clicked() && !learnt {
            host.set(pkey, if on { 0.0 } else { 1.0 }, None);
        }
    }
}

/// The splits between the modules: a mark and its frequency, each the kit's cell (dragged,
/// the wheel, typed on a double-click, its menu and learn).
#[allow(clippy::too_many_arguments)]
fn splits(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &CulmenInk,
    ms: &MaxSettings,
) {
    let (nx, ny, _, _) = BANDS;
    let w = mod_w();
    for i in 0..2 {
        let shown = (ms.count == 3) || (ms.count == 2 && i == 0);
        if !shown {
            st.summit.hits.splits[i] = Rect::NOTHING;
            continue;
        }
        let gxm = nx + 11.0 + (i + 1) as f32 * (w + GAP) - GAP * 0.5;
        let cell = (gxm - 38.0, ny + 129.0, 76.0, 32.0);
        let paint = |b: &mut Brush, rect: Rect, s: &Style, kst: KitState, l: &CellLook<'_>| {
            let k = m.k;
            if kst.hovered || kst.active {
                b.rrect(rect, 3.0 * k, Fill::Solid(with_alpha(p.acc, 0.12)));
            }
            let t = |dx: f32, dy: f32| m.p(gxm + dx, ny + dy);
            b.polygon(&[t(0.0, 132.0), t(-5.0, 140.0), t(5.0, 140.0)], p.acc);
            sans(11.5, p.ink, Weight::SemiBold).put(
                b,
                s,
                m,
                (gxm, ny + 154.0),
                72.0,
                Align2::CENTER_CENTER,
                Src::Str(l.value),
            );
            if kst.focused {
                crate::kit::focus_ring(b, rect, 3.0 * k, s);
            }
        };
        let key = if i == 0 { "x1" } else { "x2" };
        let r = summit::well_ui(ui, s, m, host, key, cell, &summit::hz, &paint);
        st.summit.hits.splits[i] = r;
        let _ = MIN_GAP;
    }
}

/// The level in and out at a screen point of `plot`.
fn level_at(q: Pos2, plot: Rect) -> (f32, f32) {
    (
        LO + (q.x - plot.left()) / plot.width().max(1.0) * -LO,
        LO + (plot.bottom() - q.y) / plot.height().max(1.0) * -LO,
    )
}

/// A ratio from a slope of output against input: 1 / slope, in the parameter's range and
/// rounded as its well prints it.
fn ratio_of(slope: f32) -> f32 {
    let r = if slope <= 0.01 { 100.0 } else { 1.0 / slope };
    let r = r.clamp(0.1, 100.0);
    if r >= 1.0 {
        (r * 10.0).round() / 10.0
    } else {
        1.0 / ((1.0 / r * 10.0).round() / 10.0)
    }
}

/// The selected band's curve, large: its thresholds as handles dragged along the line, a
/// side's slope dragged for its ratio, its ranges as dashed limit lines dragged up and down,
/// the band's level now a dot.
#[allow(clippy::too_many_arguments)]
fn curve(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    m: &Map,
    p: &CulmenInk,
    ms: &MaxSettings,
    band: usize,
) {
    let (x, y, w, h) = CURVE;
    let k = m.k;
    let rect = m.r(x, y, w, h);
    let plot = Rect::from_min_max(m.p(x + 10.0, y + 10.0), m.p(x + w - 10.0, y + h - 10.0));
    let bs = ms.bands[band];
    let g = bs.gain_db;
    let out_of = |l: f32| multiplex::transfer_db(l, &bs) + g;
    let pos = |i: f32, o: f32| {
        pos2(
            plot.left() + ((i - LO) / -LO).clamp(0.0, 1.0) * plot.width(),
            plot.bottom() - ((o - LO) / -LO).clamp(0.0, 1.0) * plot.height(),
        )
    };
    let thr_p = pos(bs.thr_db, out_of(bs.thr_db));
    let lo_p = pos(bs.thr_lo_db, out_of(bs.thr_lo_db));
    let resp = ui.interact(
        rect,
        ui.id().with(("culmen-curve", band)),
        Sense::click_and_drag(),
    );
    let hover = resp.hover_pos();
    // The limit lines: out = in − range (above), out = in + range (below), with the gain.
    let up_y = |i: f32| pos(i, i - bs.range_db + g).y;
    let lo_y = |i: f32| pos(i, i + bs.range_lo_db + g).y;
    let pick = |q: Pos2| -> Option<Grab> {
        if !plot.expand(6.0 * k).contains(q) {
            return None;
        }
        if q.distance(thr_p) < 9.0 * k {
            return Some(Grab::Thr(false));
        }
        if q.distance(lo_p) < 9.0 * k {
            return Some(Grab::Thr(true));
        }
        let (lv, _) = level_at(q, plot);
        let on_curve = (pos(lv, out_of(lv)).y - q.y).abs() < 8.0 * k;
        if on_curve && lv > bs.thr_db {
            return Some(Grab::Ratio(false));
        }
        if on_curve && lv < bs.thr_lo_db {
            return Some(Grab::Ratio(true));
        }
        if (up_y(lv) - q.y).abs() < 6.0 * k {
            return Some(Grab::Range(false));
        }
        if (lo_y(lv) - q.y).abs() < 6.0 * k {
            return Some(Grab::Range(true));
        }
        None
    };
    let face = &mut st.summit;
    let mine = |g: Option<Grab>| matches!(g, Some(Grab::Thr(_) | Grab::Ratio(_) | Grab::Range(_)));
    let held = if mine(face.drag) { face.drag } else { None };
    let hot = held.or(hover.and_then(pick));
    face.hits.curve = rect;
    face.hits.plot = plot;
    let col = band_ink(p, band);
    let level = face
        .now
        .heard
        .then_some((face.now.levels[band], face.now.last.bands_db[band]));
    with_brush(ui.painter(), |b| {
        b.rrect(rect, 6.0 * k, Fill::Solid(p.vfd));
        b.rrect_stroke(rect, 6.0 * k, k, p.edge);
        for db in [-48.0f32, -36.0, -24.0, -12.0] {
            let q = pos(db, db);
            b.vline(q.x, plot.top(), plot.bottom(), k, p.vgrid);
            b.hline(plot.left(), plot.right(), q.y, k, p.vgrid);
        }
        let painter_clip = |b: &mut Brush, a: Pos2, z: Pos2, c: egui::Color32, hot: bool| {
            b.dashed(
                &[a, z],
                if hot { 1.8 } else { 1.0 } * k,
                c,
                3.0 * k,
                3.0 * k,
            );
        };
        // Above: from where out = in − range meets the floor to the top's edge.
        let a0 = (LO + bs.range_db - g).max(LO);
        painter_clip(
            b,
            pos(a0, a0 - bs.range_db + g),
            pos(0.0, -bs.range_db + g),
            with_alpha(p.red, 0.55),
            hot == Some(Grab::Range(false)),
        );
        let b1 = (-bs.range_lo_db - g).min(0.0);
        painter_clip(
            b,
            pos(LO, LO + bs.range_lo_db + g),
            pos(b1, b1 + bs.range_lo_db + g),
            with_alpha(p.green, 0.55),
            hot == Some(Grab::Range(true)),
        );
        two_sided(
            b,
            plot,
            &bs,
            if bs.on { col } else { p.v_dim },
            2.0 * k,
            p,
            level,
            k,
        );
        for (q, grab, c) in [
            (thr_p, Grab::Thr(false), p.red),
            (lo_p, Grab::Thr(true), p.green),
        ] {
            let r = if hot == Some(grab) { 6.0 } else { 4.6 } * k;
            b.circle(q, r, Fill::Solid(p.vfd));
            b.circle_stroke(q, r, 2.0 * k, c);
        }
        if matches!(hot, Some(Grab::Ratio(_))) {
            let lower = hot == Some(Grab::Ratio(true));
            let mut pts = [Pos2::ZERO; 121];
            let mut n = 0;
            for i in 0..121 {
                let l = LO + i as f32 * 0.5;
                if (lower && l <= bs.thr_lo_db) || (!lower && l >= bs.thr_db) {
                    pts[n] = pos(l, out_of(l));
                    n += 1;
                }
            }
            b.polyline(&pts[..n], 3.2 * k, with_alpha(col, 0.45));
        }
    });
    // Gestures: one undo step each.
    if resp.drag_started() {
        let at = ui.input(|i| i.pointer.press_origin()).or(hover);
        face.drag = at.and_then(pick);
    }
    if let (Some(gr), Some(q)) = (held.or(face.drag), resp.interact_pointer_pos()) {
        if resp.dragged() && mine(Some(gr)) {
            let (lv, out) = level_at(q, plot);
            let out = out - g;
            let r1 = |v: f32| (v * 10.0).round() / 10.0;
            match gr {
                Grab::Thr(false) => {
                    let v = r1(lv).clamp(bs.thr_lo_db.max(-60.0), 0.0);
                    host.set(key(band, "thr"), v, Some("curve"));
                }
                Grab::Thr(true) => {
                    let v = r1(lv).clamp(-90.0, bs.thr_db);
                    host.set(key(band, "thr_lo"), v, Some("curve"));
                }
                Grab::Ratio(false) if lv > bs.thr_db + 0.5 => {
                    let slope = (out - bs.thr_db) / (lv - bs.thr_db);
                    host.set(key(band, "ratio"), ratio_of(slope), Some("curve"));
                }
                Grab::Ratio(true) if lv < bs.thr_lo_db - 0.5 => {
                    let slope = (out - bs.thr_lo_db) / (lv - bs.thr_lo_db);
                    host.set(key(band, "ratio_lo"), ratio_of(slope), Some("curve"));
                }
                Grab::Range(false) => {
                    host.set(
                        key(band, "range"),
                        r1(lv - out).clamp(0.0, 60.0),
                        Some("curve"),
                    );
                }
                Grab::Range(true) => {
                    host.set(
                        key(band, "range_lo"),
                        r1(out - lv).clamp(0.0, 60.0),
                        Some("curve"),
                    );
                }
                _ => {}
            }
        }
    }
    if resp.drag_stopped() && mine(face.drag) {
        face.drag = None;
        host.end_gesture();
    }
    if resp.double_clicked() {
        let reset = |host: &mut dyn FxHost, f: &str| {
            let key = key(band, f);
            let d = host.spec().param(key).map_or(1.0, |i| i.default);
            host.set(key, d, None);
        };
        match hover.and_then(pick) {
            Some(Grab::Ratio(false)) => reset(host, "ratio"),
            Some(Grab::Ratio(true)) => reset(host, "ratio_lo"),
            Some(Grab::Range(false)) => reset(host, "range"),
            Some(Grab::Range(true)) => reset(host, "range_lo"),
            _ => {}
        }
    }
    match hot {
        Some(Grab::Thr(_)) => ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal),
        Some(Grab::Ratio(_) | Grab::Range(_)) => {
            ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeVertical)
        }
        _ => {}
    }
    if resp.hovered() {
        hint::set_text(
            ui.ctx(),
            frame::tr("max.card.curve"),
            frame::tr("face.culmen.curve_tip"),
            Caps::NONE,
        );
    }
}

/// The selected band's numbers: where it listens under its curve; beside it, threshold,
/// ratio and range above and below in wells (each the kit's cell: dragged, typed, its
/// menu), then Knee, Attack, Release and Gain.
#[allow(clippy::too_many_arguments)]
fn editor(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &CulmenInk,
    band: usize,
) {
    let (nx, ny, _, _) = BANDS;
    let hits = &mut st.summit.hits;
    // Where it listens: Stereo, Mid, Side.
    let kw3 = (CURVE.2 - 8.0) / 3.0;
    let place = key(band, "place");
    let now = host.spec().get(place).round() as usize;
    let mut picked = None;
    const WORDS: [&str; 3] = ["mb.place.0", "mb.place.1", "mb.place.2"];
    for (i, word) in WORDS.iter().enumerate() {
        let (r, clicked) = key_ui(
            ui,
            s,
            m,
            p,
            host,
            (CURVE.0 + i as f32 * (kw3 + 4.0), ny + 312.0, kw3, 24.0),
            Src::Key(word),
            i == now,
            Role::Choice(place),
            ui.id().with(("culmen-place", i)),
            frame::tr(word),
            frame::tr("fx.max.place_tip"),
        );
        hits.place[i] = r;
        if clicked && i != now {
            picked = Some(i);
        }
    }
    if let Some(i) = picked {
        host.set(place, i as f32, None);
    }
    // The curve's numbers in wells.
    let rx0 = nx + 196.0;
    let cols = [nx + 294.0, nx + 364.0, nx + 434.0];
    let (red, green) = if p.light {
        (p.red_p, p.green_p)
    } else {
        (p.red, p.green)
    };
    with_brush(ui.painter(), |b| {
        for (cx, word) in cols
            .iter()
            .zip(["fx.max.thr", "fx.max.ratio", "fx.max.range"])
        {
            fit_caps(
                b,
                s,
                m,
                11.0,
                p.label,
                0.05,
                Weight::Regular,
                Src::Key(word),
                68.0,
            )
            .put(
                b,
                s,
                m,
                (*cx, ny + 172.0),
                76.0,
                Align2::CENTER_CENTER,
                Src::Key(word),
            );
        }
        for (j, (word, c)) in [("max.above", red), ("max.below", green)]
            .into_iter()
            .enumerate()
        {
            let wy = ny + 178.0 + j as f32 * 26.0;
            b.circle(m.p(rx0 + 4.0, wy + 11.0), 3.6 * m.k, Fill::Solid(c));
            fit_caps(
                b,
                s,
                m,
                11.0,
                c,
                0.05,
                Weight::SemiBold,
                Src::Key(word),
                60.0,
            )
            .put(
                b,
                s,
                m,
                (rx0 + 12.0, wy + 15.0),
                64.0,
                Align2::LEFT_CENTER,
                Src::Key(word),
            );
        }
    });
    let fields: [(&str, Pill<'static>); 6] = [
        ("thr", &summit::db1),
        ("ratio", &summit::ratio),
        ("range", &summit::db_width),
        ("thr_lo", &summit::db1),
        ("ratio_lo", &summit::ratio),
        ("range_lo", &summit::db_width),
    ];
    let paint = |b: &mut Brush, rect: Rect, s: &Style, kst: KitState, l: &CellLook<'_>| {
        let k = m.k;
        summit::well(b, m, p, rect);
        if kst.hovered || kst.active {
            b.rrect_stroke(rect, 3.0 * k, k, with_alpha(p.acc, 0.6));
        }
        let (num, unit) = summit::split(l.value);
        summit::pair_in(b, s, m, rect, num, unit, 12.5, p.ink, p.dim);
        if kst.focused {
            crate::kit::focus_ring(b, rect, 3.0 * k, s);
        }
    };
    for (i, (field, pill)) in fields.into_iter().enumerate() {
        let wy = ny + 178.0 + (i / 3) as f32 * 26.0;
        let cx = cols[i % 3];
        let r = summit::well_ui(
            ui,
            s,
            m,
            host,
            key(band, field),
            (cx - 31.0, wy, 62.0, 22.0),
            pill,
            &paint,
        );
        st.summit.hits.wells[i] = r;
    }
    // Knee, Attack, Release, Gain.
    let knobs: [(&str, &str, Pill<'static>, bool); 4] = [
        ("knee", "fx.max.knee", &summit::db_width, false),
        ("att", "fx.max.att", &summit::msec, false),
        ("rel", "fx.max.rel", &summit::msec, false),
        ("gain", "fx.group.gain", &summit::db_signed, true),
    ];
    for (i, (field, label, pill, bipolar)) in knobs.into_iter().enumerate() {
        let e = Enc {
            cw: 68.0,
            bipolar,
            value: foot::<60, 21, 68>,
            ..summit::small(
                key(band, field),
                label,
                nx + 230.0 + i as f32 * 72.0,
                ny + 245.0,
            )
        };
        let r = enc_ui(ui, s, m, p, host, &e, pill, false);
        let h = &mut st.summit.hits;
        match i {
            0 => h.knee = r,
            1 => h.att = r,
            2 => h.rel = r,
            _ => h.gain = r,
        }
    }
    let _ = caps;
}
