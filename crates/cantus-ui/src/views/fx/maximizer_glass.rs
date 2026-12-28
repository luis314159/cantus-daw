//! The summit's two displays, dark in every theme (`maximizer_summit.rs`): **the loudness**
//! — a tall column where the momentary and short-term bars climb to the target, the summit
//! mark, the integrated value big with its verdict, every reading in words, the target's menu
//! and its value, *Learn drive* and *Reset* — and **the gain over time**: the output's peaks
//! over the input's, the brickwall's reduction hanging from the top, the ceiling a line you
//! drag, a lane per band. Every number is the unit's: its parameters, the loudness measured
//! from its telemetry's energies, the telemetry's columns.

use super::super::board::{self as bd, Map, Words};
use super::super::frame;
use super::super::host::FxHost;
use super::summit::{self, caps, menu_box, sans, text_w, Grab, Plus, Signed, Verdict, HIST, LOUD};
use super::{learn, target_of, State, HISTORY, TARGETS};
use crate::i18n::{t, tf};
use crate::kit::cell::CellLook;
use crate::kit::color::{mix, with_alpha};
use crate::kit::hint::{self, Caps};
use crate::kit::skin::boards::CulmenInk;
use crate::kit::skin::Weight;
use crate::kit::text::Src;
use crate::kit::{with_brush, Brush, Fill, State as KitState, Style};
use cantus_dsp::culmen::MaxSettings;
use egui::{pos2, Align2, Color32, Pos2, Rect, Sense};
use std::fmt::Write as _;

/// The column's scale, LUFS.
const L0: f32 = -6.0;
const L1: f32 = -30.0;
/// The gain over time's scale, dB.
const DB0: f32 = 0.0;
const DB1: f32 = -24.0;
/// Columns of 10 ms joined into one point of the picture (50 ms: the song's beats over its
/// bed, as the board draws it).
const JOIN: usize = 5;
/// A lane's gain is drawn this many points per dB.
const LANE_PX: f32 = 2.5;

/// The band colours of the lanes and the modules: low, mid, high, full.
pub(super) fn band_ink(p: &CulmenInk, band: usize) -> Color32 {
    [p.low, p.mid_band, p.high, p.full_t][band.min(3)]
}

/// The bands' short names (lanes, modules).
pub(super) const BAND_NAMES: [&str; 4] = [
    "face.culmen.band.lo",
    "face.culmen.band.mid",
    "face.culmen.band.hi",
    "face.culmen.band.all",
];

/// `−14.2`, or a dash while there is nothing to read.
struct Lu(Option<f64>);

impl std::fmt::Display for Lu {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.0 {
            Some(v) if v.is_finite() && v > -99.0 => write!(f, "{}", Signed(v as f32, 1)),
            _ => f.write_str("\u{2014}"),
        }
    }
}

/// The verdict on the loudness measured against the target, in short words.
fn verdict(integrated: Option<f64>, max_tp: f32, target: f32, ceiling: f32) -> (Verdict, String) {
    let Some(i) = integrated.filter(|v| v.is_finite() && *v > -99.0) else {
        return (Verdict::None, t("face.culmen.none"));
    };
    let tol = target_of(target, ceiling).map_or(1.0, |i| TARGETS[i].tolerance) as f64;
    let diff = i - target as f64;
    if max_tp > ceiling + 0.005 {
        let db = format!("{}", Plus(max_tp - ceiling));
        return (Verdict::Fail, tf("face.culmen.tp", &[("db", &db)]));
    }
    let lu = format!("{}", Plus(diff as f32));
    if diff.abs() <= tol {
        (Verdict::Pass, tf("face.culmen.on", &[("lu", &lu)]))
    } else if diff > 0.0 {
        let lu = format!("{:.1}", diff);
        (Verdict::Fail, tf("face.culmen.loud", &[("lu", &lu)]))
    } else {
        let lu = format!("{:.1}", -diff);
        (Verdict::Fail, tf("face.culmen.quiet", &[("lu", &lu)]))
    }
}

/// The target's name: a delivery's, or Custom with its number.
fn target_name(target: f32, ceiling: f32) -> String {
    match target_of(target, ceiling) {
        Some(i) => t(TARGETS[i].key),
        None => format!("{} {}", t("max.target.custom"), Signed(target, 1)),
    }
}

/// The loudness display: the target in its title row, the column, the integrated value and
/// its verdict, the readings, *Learn drive* and *Reset*.
#[allow(clippy::too_many_arguments)]
pub(super) fn loudness(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &CulmenInk,
    ms: &MaxSettings,
) {
    let (x, y, w, h) = LOUD;
    let target = host.spec().get("target");
    let ceiling = ms.limiter.ceiling_db;
    let integrated = st.integrated();
    let lang = crate::i18n::locale();
    // The words, made when what they say changes.
    let vkey = (
        integrated.map(|v| (v * 20.0).round() as i64),
        (st.max_tp.max(-1_000.0) * 200.0).round() as i32,
        target.to_bits(),
        ceiling.to_bits(),
    );
    let face = &mut st.summit;
    if face
        .verdict
        .as_ref()
        .is_none_or(|v| v.0 != vkey || v.1 != lang)
    {
        let (v, words) = verdict(integrated, st.max_tp, target, ceiling);
        face.verdict = Some((vkey, lang, v, words));
    }
    if face
        .target
        .as_ref()
        .is_none_or(|v| v.0 != target.to_bits() || v.1 != ceiling.to_bits() || v.2 != lang)
    {
        face.target = Some((
            target.to_bits(),
            ceiling.to_bits(),
            lang,
            target_name(target, ceiling),
        ));
    }
    with_brush(ui.painter(), |b| {
        caps(12.0, p.v_ink, 0.18, Weight::SemiBold).put(
            b,
            s,
            m,
            (x + 16.0, y + 21.0),
            110.0,
            Align2::LEFT_CENTER,
            Src::Key("max.card.loudness"),
        );
    });
    target_ui(host, st, ui, s, m, p, target, ceiling);
    column(st, ui, s, m, p, target);
    readings(st, ui, s, m, p, integrated);
    actions(host, st, ui, s, m, p);
    let _ = (w, h);
}

/// The target: a menu of the usual deliveries, and its value in a well beside it (dragged,
/// typed, its menu and learn: the kit's cell).
#[allow(clippy::too_many_arguments)]
fn target_ui(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &CulmenInk,
    target: f32,
    ceiling: f32,
) {
    let (x, y, w, _) = LOUD;
    let (tvw, fw) = (70.0, 108.0);
    let fx0 = x + w - 10.0 - tvw - 6.0 - fw;
    let id = ui.id().with("culmen-target");
    let name = st.summit.target.as_ref().map_or("", |v| v.3.as_str());
    let inks = (p.field, p.vgrid_hi, p.v_ink, p.v_dim);
    let (r, _, at) = menu_box(
        ui,
        s,
        m,
        inks,
        (fx0, y + 7.0, fw, 22.0),
        (8.0, 9.0),
        id,
        name,
        frame::tr("fx.max.target"),
        frame::tr("face.culmen.target_tip"),
    );
    st.summit.hits.target_menu = r;
    if let Some(at) = at {
        let preset = target_of(target, ceiling);
        let items: Vec<crate::kit::menu::Item<'_>> = TARGETS
            .iter()
            .enumerate()
            .map(|(i, t)| frame::radio(Src::Key(t.key), preset == Some(i)))
            .collect();
        if let Some(i) = super::super::controls::list(ui, s, id, at, fw + 60.0, &items) {
            let t = TARGETS[i];
            host.set_many(
                &[("target", t.lufs), ("ceiling", t.ceiling)],
                "cmd.max_target",
            );
        }
    }
    let field = (p.field, p.vgrid_hi, p.v_ink, p.v_dim);
    let paint = move |b: &mut Brush, rect: Rect, s: &Style, st: KitState, l: &CellLook<'_>| {
        let k = m.k;
        let g = if st.hovered || st.active {
            mix(field.0, field.2, 0.06)
        } else {
            field.0
        };
        b.rrect(rect, 3.0 * k, Fill::Solid(g));
        b.rrect_stroke(rect, 3.0 * k, k, field.1);
        let (num, unit) = summit::split(l.value);
        summit::pair_in(b, s, m, rect, num, unit, 11.5, field.2, field.3);
        if st.focused {
            crate::kit::focus_ring(b, rect, 3.0 * k, s);
        }
    };
    st.summit.hits.target = summit::well_ui(
        ui,
        s,
        m,
        host,
        "target",
        (x + w - 10.0 - tvw, y + 7.0, tvw, 22.0),
        &summit::lufs,
        &paint,
    );
}

/// The column: momentary and short-term climbing to the target (the summit mark), the
/// integrated a white bar across both, the scale at its left.
fn column(st: &mut State, ui: &mut egui::Ui, s: &Style, m: &Map, p: &CulmenInk, target: f32) {
    let (x, y, _, h) = LOUD;
    let (c0, c1) = (y + 52.0, y + h - 40.0);
    let yl = |l: f32| c0 + (L0 - l.clamp(L1, L0)) / (L0 - L1) * (c1 - c0);
    let bx = x + 56.0;
    let k = m.k;
    let rect = m.r(bx - 40.0, c0 - 24.0, 120.0, c1 - c0 + 48.0);
    st.summit.hits.column = rect;
    let mom = st.loud.momentary;
    let short = st.loud.short_term;
    let integrated = st.integrated();
    with_brush(ui.painter(), |b| {
        let scale = sans(11.0, p.v_dim, Weight::Regular);
        let mut buf = std::mem::take(&mut st.summit.buf);
        for l in [-6.0f32, -10.0, -14.0, -18.0, -22.0, -26.0, -30.0] {
            buf.clear();
            let _ = write!(buf, "{}", Signed(l, 0));
            scale.put(
                b,
                s,
                m,
                (bx - 8.0, yl(l) + 4.0),
                40.0,
                Align2::RIGHT_CENTER,
                Src::Str(&buf),
            );
            b.hline(
                m.p(bx - 4.0, 0.0).x,
                m.p(bx, 0.0).x,
                m.p(0.0, yl(l)).y,
                k,
                p.v_dim,
            );
        }
        st.summit.buf = buf;
        scale.put(
            b,
            s,
            m,
            (bx - 8.0, c0 - 14.0),
            50.0,
            Align2::RIGHT_CENTER,
            Src::Str("LUFS"),
        );
        for (i, (v, word)) in [(mom, "face.culmen.m"), (short, "face.culmen.s")]
            .into_iter()
            .enumerate()
        {
            let xx = bx + 4.0 + i as f32 * 22.0;
            b.rrect(
                m.r(xx, c0, 16.0, c1 - c0),
                2.0 * k,
                Fill::Solid(p.bar_ground),
            );
            if v.is_finite() && v as f32 > L1 {
                let top = yl(v as f32);
                b.rrect(
                    m.r(xx, top, 16.0, c1 - top),
                    2.0 * k,
                    Fill::V(p.bar0, p.bar1),
                );
            }
            sans(11.0, p.v_ink, Weight::SemiBold).put(
                b,
                s,
                m,
                (xx + 8.0, c1 + 17.0),
                20.0,
                Align2::CENTER_CENTER,
                Src::Key(word),
            );
        }
        // The target: the summit mark and its line across both bars.
        let ty = m.p(0.0, yl(target)).y;
        b.dashed(
            &[
                pos2(m.p(bx - 2.0, 0.0).x, ty),
                pos2(m.p(bx + 48.0, 0.0).x, ty),
            ],
            1.6 * k,
            p.green,
            4.0 * k,
            2.0 * k,
        );
        let tyb = yl(target);
        b.polygon(
            &[
                m.p(bx + 52.0, tyb),
                m.p(bx + 66.0, tyb - 9.0),
                m.p(bx + 66.0, tyb + 9.0),
            ],
            p.green,
        );
        if let Some(i) = integrated.filter(|v| v.is_finite() && *v as f32 > L1) {
            let iy = m.p(0.0, yl(i as f32)).y;
            b.hline(m.p(bx, 0.0).x, m.p(bx + 46.0, 0.0).x, iy, 2.4 * k, p.white);
        }
    });
    if ui.rect_contains_pointer(rect) {
        hint::set_text(
            ui.ctx(),
            frame::tr("face.culmen.column"),
            frame::tr("face.culmen.column_tip"),
            Caps::NONE,
        );
    }
}

/// The integrated value big, its verdict (or the learning under way), and the readings:
/// momentary, short-term, range, true peak, PLR, the input's loudness.
fn readings(
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &CulmenInk,
    integrated: Option<f64>,
) {
    let (x, y, w, _) = LOUD;
    let rx = x + 146.0;
    let tp = (st.max_tp > -99.0).then_some(st.max_tp as f64);
    let plr = match (tp, integrated) {
        (Some(a), Some(i)) if i.is_finite() && i > -99.0 => Some(a - i),
        _ => None,
    };
    let rows: [(&str, Option<f64>, &str, &str); 6] = [
        ("max.momentary", Some(st.loud.momentary), "LUFS", ""),
        ("max.short", Some(st.loud.short_term), "LUFS", ""),
        ("max.range", st.loud.range(), "LU", ""),
        ("max.tp_max", tp, "dB", "face.culmen.tp_tip"),
        ("max.plr", plr, "dB", "max.plr_tip"),
        (
            "max.input",
            st.loud_in.integrated(),
            "LUFS",
            "max.input_tip",
        ),
    ];
    // While learning, the verdict's line says how far it got.
    let learning = st.learn.as_ref().map(|l| match l.measured() {
        Some(v) => tf(
            "face.culmen.learning",
            &[("lufs", &format!("{}", Lu(Some(v))))],
        ),
        None => t("max.learn.waiting"),
    });
    let face = &mut st.summit;
    let (verdict, words) = face
        .verdict
        .as_ref()
        .map_or((Verdict::None, ""), |v| (v.2, v.3.as_str()));
    face.now.pass = verdict == Verdict::Pass;
    let mut buf = std::mem::take(&mut face.buf);
    with_brush(ui.painter(), |b| {
        caps(11.5, p.v_dim, 0.16, Weight::Regular).put(
            b,
            s,
            m,
            (rx, y + 58.0),
            w - 156.0,
            Align2::LEFT_CENTER,
            Src::Key("max.integrated"),
        );
        buf.clear();
        let _ = write!(buf, "{}", Lu(integrated));
        let big = Words::new(36.0, p.hero).weight(Weight::Regular);
        let bw = text_w(b, s, m, &big, Src::Str(&buf));
        big.put(
            b,
            s,
            m,
            (rx, y + 96.0),
            bw + 8.0,
            Align2::LEFT_CENTER,
            Src::Str(&buf),
        );
        sans(13.0, p.v_dim, Weight::Regular).put(
            b,
            s,
            m,
            (rx + bw + 6.0, y + 96.0),
            40.0,
            Align2::LEFT_CENTER,
            Src::Str("LUFS"),
        );
        let k = m.k;
        let dot = m.p(rx + 6.0, y + 114.0);
        let (ink, text) = match (&learning, verdict) {
            (Some(l), _) => (p.v_ink, l.as_str()),
            (None, Verdict::Pass) => {
                b.circle(dot, 4.5 * k, Fill::Solid(p.green));
                (p.green, words)
            }
            (None, Verdict::Fail) => {
                let pts = [
                    dot + egui::vec2(0.0, -5.0) * k,
                    dot + egui::vec2(5.0, 4.0) * k,
                    dot + egui::vec2(-5.0, 4.0) * k,
                    dot + egui::vec2(0.0, -5.0) * k,
                ];
                b.polyline(&pts, 1.5 * k, p.red);
                (p.red, words)
            }
            (None, Verdict::None) => (p.v_dim, words),
        };
        if learning.is_some() {
            b.circle_stroke(dot, 4.0 * k, 1.4 * k, p.outc);
        }
        sans(11.5, ink, Weight::Regular).put(
            b,
            s,
            m,
            (rx + 18.0, y + 118.0),
            x + w - 10.0 - rx - 18.0,
            Align2::LEFT_CENTER,
            Src::Str(text),
        );
        for (i, (key, v, unit, _)) in rows.iter().enumerate() {
            let ry = y + 146.0 + i as f32 * 18.5;
            caps(11.0, p.v_dim, 0.05, Weight::Regular).put(
                b,
                s,
                m,
                (rx, ry),
                w - 156.0 - 50.0,
                Align2::LEFT_CENTER,
                Src::Key(key),
            );
            buf.clear();
            let _ = write!(buf, "{}", Lu(*v));
            sans(13.0, p.v_ink, Weight::SemiBold).put(
                b,
                s,
                m,
                (x + w - 46.0, ry),
                70.0,
                Align2::RIGHT_CENTER,
                Src::Str(&buf),
            );
            sans(11.0, p.v_dim, Weight::Regular).put(
                b,
                s,
                m,
                (x + w - 42.0, ry),
                40.0,
                Align2::LEFT_CENTER,
                Src::Str(unit),
            );
        }
    });
    face.buf = buf;
    // Each reading names itself where the pointer is.
    if let Some(pt) = ui.ctx().pointer_hover_pos() {
        let area = m.r(rx - 4.0, y + 132.0, x + w - rx, 6.0 * 18.5 + 4.0);
        if area.contains(pt) {
            let i = ((pt.y - area.top()) / (18.5 * m.k)).max(0.0) as usize;
            let (key, _, _, tip) = rows[i.min(5)];
            let tip = if tip.is_empty() { "" } else { frame::tr(tip) };
            hint::set_text(ui.ctx(), frame::tr(key), tip, Caps::NONE);
        }
        let big = m.r(rx - 4.0, y + 44.0, x + w - rx, 82.0);
        if big.contains(pt) {
            hint::set_text(
                ui.ctx(),
                frame::tr("max.integrated"),
                frame::tr("face.culmen.integrated_tip"),
                Caps::NONE,
            );
        }
    }
}

/// *Learn drive* (lit while it learns; a click stops it) and *Reset*: two keys on the glass.
fn actions(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &CulmenInk,
) {
    let (x, y, w, h) = LOUD;
    let ky = y + h - 32.0;
    let learning = st.learn.is_some();
    let keys = [
        (
            x + w - 12.0 - 62.0 - 8.0 - 104.0,
            104.0,
            if learning {
                "face.culmen.stop"
            } else {
                "max.learn"
            },
            "max.learn",
        ),
        (x + w - 12.0 - 62.0, 62.0, "max.reset", "max.reset"),
    ];
    for (i, (kx, kw, word, name)) in keys.into_iter().enumerate() {
        let r = m.r(kx, ky, kw, 24.0);
        let resp = ui.interact(r, ui.id().with(("culmen-act", i)), Sense::click());
        resp.widget_info(|| {
            egui::WidgetInfo::labeled(egui::WidgetType::Button, true, frame::tr(word))
        });
        let lit = i == 0 && learning;
        let kst = KitState::of(&resp, lit);
        with_brush(ui.painter(), |b| {
            let k = m.k;
            let (top, foot) = if lit {
                (mix(p.act0, p.outc, 0.35), mix(p.act1, p.outc, 0.2))
            } else if kst.hovered {
                (mix(p.act0, p.white, 0.06), p.act1)
            } else {
                (p.act0, p.act1)
            };
            b.rrect(r, 3.0 * k, Fill::V(top, foot));
            b.rrect_stroke(r, 3.0 * k, k, if lit { p.outc } else { p.vgrid_hi });
            sans(11.5, p.v_ink, Weight::Regular).put(
                b,
                s,
                m,
                (kx + kw * 0.5, ky + 16.5),
                kw - 6.0,
                Align2::CENTER_CENTER,
                Src::Key(word),
            );
            if kst.focused {
                crate::kit::focus_ring(b, r, 3.0 * k, s);
            }
        });
        if resp.hovered() {
            // The learned outcome is told on the key once a session has ended.
            let words = if i == 0 {
                st.learned
                    .as_ref()
                    .map(|o| o.words())
                    .unwrap_or_else(|| t("max.learn_tip"))
            } else {
                t("max.reset_tip")
            };
            hint::set_text(ui.ctx(), frame::tr(name), &words, Caps::NONE);
        }
        match (i, resp.clicked()) {
            (0, true) => learn::toggle(host, st),
            (1, true) => st.reset_loudness(),
            _ => {}
        }
        if i == 0 {
            st.summit.hits.learn = r;
        } else {
            st.summit.hits.reset = r;
        }
    }
}

/// An area under a line down to `base`, its colour by height: `top_c` at `y_top`, `foot_c`
/// at `base` (the board's gradient).
fn shaded_area(
    b: &mut Brush,
    pts: &[Pos2],
    base: f32,
    y_top: f32,
    top_c: Color32,
    foot_c: Color32,
) {
    let at = |y: f32| {
        let f = ((y - y_top) / (base - y_top).max(1.0)).clamp(0.0, 1.0);
        mix(top_c, foot_c, f)
    };
    for w in pts.windows(2) {
        let (a, c) = (w[0], w[1]);
        let (a0, c0) = (pos2(a.x, base), pos2(c.x, base));
        b.shaded_tri([a, c, c0], [at(a.y), at(c.y), foot_c]);
        b.shaded_tri([a, c0, a0], [at(a.y), foot_c, foot_c]);
    }
}

/// A lane's value: `+0.0`, `−2.6` (a lift or nothing with a plus).
struct Lane(f32);

impl std::fmt::Display for Lane {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.0 <= -0.05 {
            write!(f, "\u{2212}{:.1}", -self.0)
        } else {
            write!(f, "+{:.1}", self.0.max(0.0))
        }
    }
}

/// The gain over time: the output's peaks (filled) over the input's (a line), the
/// brickwall's reduction from the top, the ceiling dashed (dragged), a lane per band; the
/// live readings in the title row.
#[allow(clippy::too_many_arguments)]
pub(super) fn history(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &CulmenInk,
    ms: &MaxSettings,
) {
    let (x, y, w, h) = HIST;
    let (gx0, gx1) = (x + 96.0, x + w - 14.0);
    let (hy0, hy1) = (y + 44.0, y + h - 106.0);
    let yb = |db: f32| hy0 + (DB0 - db.clamp(DB1, DB0)) / (DB0 - DB1) * (hy1 - hy0);
    let k = m.k;
    let plot = Rect::from_min_max(m.p(gx0, hy0), m.p(gx1, hy1));
    let area = plot.expand2(egui::vec2(10.0 * k, 8.0 * k));
    let resp = ui.interact(
        area,
        ui.id().with("culmen-history"),
        Sense::click_and_drag(),
    );
    let face = &mut st.summit;
    face.hits.history = plot;
    let ceiling = ms.limiter.ceiling_db;
    let cy = m.p(0.0, yb(ceiling)).y;
    let hover = resp.hover_pos();
    let near = hover.is_some_and(|q| area.contains(q) && (q.y - cy).abs() < 6.0 * k);
    let hot = near || face.drag == Some(Grab::Ceiling);
    // The points: JOIN columns each, the newest at the right edge.
    let hist = &face.hist;
    let n = hist.len();
    let slots = HISTORY / JOIN;
    let groups = n.div_ceil(JOIN).min(slots);
    let dx = (gx1 - gx0) / (slots - 1) as f32;
    let mut out = [Pos2::ZERO; HISTORY / JOIN];
    let mut inp = [Pos2::ZERO; HISTORY / JOIN];
    let mut wall = [Pos2::ZERO; HISTORY / JOIN];
    let mut top = [Pos2::ZERO; HISTORY / JOIN];
    let mut bands = [[0.0f32; 4]; HISTORY / JOIN];
    for j in 0..groups {
        let end = n - j * JOIN;
        let start = end.saturating_sub(JOIN);
        let (mut o, mut i, mut l) = (f32::NEG_INFINITY, f32::NEG_INFINITY, 0.0f32);
        let mut g = [0.0f32; 4];
        for c in hist.range(start..end) {
            o = o.max(c.output_db);
            i = i.max(c.input_db);
            l = l.max(c.limit_db);
            for (b, v) in g.iter_mut().zip(c.bands_db) {
                if v.abs() > b.abs() {
                    *b = v;
                }
            }
        }
        // Oldest first.
        let at = groups - 1 - j;
        let xx = gx1 - j as f32 * dx;
        out[at] = m.p(xx, yb(o));
        inp[at] = m.p(xx, yb(i));
        wall[at] = m.p(xx, yb(-l));
        top[at] = m.p(xx, hy0);
        bands[at] = g;
    }
    let now = face.now.last;
    let mut buf = std::mem::take(&mut face.buf);
    with_brush(&ui.painter_at(m.r(x, y, w, h)), |b| {
        caps(12.0, p.v_ink, 0.18, Weight::SemiBold).put(
            b,
            s,
            m,
            (x + 16.0, y + 21.0),
            260.0,
            Align2::LEFT_CENTER,
            Src::Key("max.card.history"),
        );
        let scale = sans(11.0, p.v_dim, Weight::Regular);
        for db in [0.0f32, -3.0, -6.0, -12.0, -18.0, -24.0] {
            let strong = db == 0.0 || db == -12.0 || db == -24.0;
            b.hline(
                plot.left(),
                plot.right(),
                m.p(0.0, yb(db)).y,
                k,
                if strong { p.vgrid_hi } else { p.vgrid },
            );
            buf.clear();
            if db == 0.0 {
                buf.push_str("0 dB");
            } else {
                let _ = write!(buf, "{}", Signed(db, 0));
            }
            scale.put(
                b,
                s,
                m,
                (gx0 - 8.0, yb(db) + 4.0),
                60.0,
                Align2::RIGHT_CENTER,
                Src::Str(&buf),
            );
        }
        // A line every two seconds back from now.
        for sec in [2.0f32, 4.0, 6.0, 8.0] {
            let xx = m.p(gx1 - sec * 100.0 / JOIN as f32 * dx, 0.0).x;
            b.dashed(
                &[pos2(xx, plot.top()), pos2(xx, plot.bottom())],
                k,
                p.vgrid,
                2.0 * k,
                4.0 * k,
            );
        }
        if groups > 1 {
            let o = &out[..groups];
            shaded_area(
                b,
                o,
                plot.bottom(),
                plot.top(),
                with_alpha(p.outc, 0.55),
                with_alpha(p.outc, 0.12),
            );
            if p.glow > 0.0 {
                // Night: the phosphor blooms round the output's edge.
                b.glow_polyline(
                    o,
                    1.2 * k,
                    p.outc,
                    with_alpha(p.outc, 0.5),
                    p.glow * 1.4 * k,
                );
            } else {
                b.polyline(o, 1.2 * k, p.outc);
            }
            b.polyline(&inp[..groups], k, with_alpha(p.inc, 0.85));
            b.between(&top[..groups], &wall[..groups], with_alpha(p.red, 0.55));
            // The reduction's edge where the wall works.
            let mut run = 0;
            for i in 0..=groups {
                let working = i < groups && wall[i].y > top[i].y + 0.05 * k;
                if !working {
                    if i - run > 1 {
                        b.polyline(&wall[run..i], 1.4 * k, p.red);
                    }
                    run = i + 1;
                }
            }
        } else {
            sans(11.5, p.v_dim, Weight::Regular).put(
                b,
                s,
                m,
                ((gx0 + gx1) * 0.5, (hy0 + hy1) * 0.5 + 4.0),
                gx1 - gx0,
                Align2::CENTER_CENTER,
                Src::Key("max.empty"),
            );
        }
        // The ceiling: dashed, heavier when it can be taken; its handle at the left.
        b.dashed(
            &[pos2(plot.left(), cy), pos2(plot.right(), cy)],
            if hot { 2.0 } else { 1.2 } * k,
            p.ceil_line,
            5.0 * k,
            4.0 * k,
        );
        let hc = pos2(plot.left(), cy);
        b.circle(
            hc,
            if hot { 5.5 } else { 4.5 } * k,
            Fill::Solid(p.ceil_line),
        );
        b.circle_stroke(hc, if hot { 5.5 } else { 4.5 } * k, 1.5 * k, p.vfd);
        legend(b, s, m, p, &mut buf, ceiling, now.limit_db, now.output_db);
        lanes(
            b,
            s,
            m,
            p,
            ms,
            &mut buf,
            &bands[..groups],
            (gx0, gx1, hy1 + 26.0),
            dx,
        );
        if host.spec().get("delta") >= 0.5 {
            bd::delta_badge(
                b,
                s,
                m,
                (gx1 - 6.0, hy1 - 26.0),
                236.0,
                p.field,
                p.outc,
                p.v_ink,
                "face.culmen.delta_on",
            );
        }
    });
    face.buf = buf;
    // The ceiling is dragged on the display; a double-click puts it back.
    if resp.drag_started() {
        let at = ui.input(|i| i.pointer.press_origin()).or(hover);
        if at.is_some_and(|q| area.contains(q) && (q.y - cy).abs() < 6.0 * k) {
            face.drag = Some(Grab::Ceiling);
        }
    }
    if let (Some(Grab::Ceiling), Some(pt)) = (face.drag, resp.interact_pointer_pos()) {
        if resp.dragged() {
            let by = (pt.y - m.p(0.0, hy0).y) / k + hy0;
            let db = DB0 - (by - hy0) / (hy1 - hy0) * (DB0 - DB1);
            let v = ((db * 10.0).round() / 10.0).clamp(DB1, 0.0);
            host.set("ceiling", v, Some("ceiling"));
        }
    }
    if resp.drag_stopped() && face.drag == Some(Grab::Ceiling) {
        face.drag = None;
        host.end_gesture();
    }
    if resp.double_clicked() && near {
        let d = host.spec().param("ceiling").map_or(-1.0, |i| i.default);
        host.set("ceiling", d, None);
    }
    if hot {
        ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeVertical);
    }
    if resp.hovered() {
        hint::set_text(
            ui.ctx(),
            frame::tr("max.card.history"),
            frame::tr("max.history_tip"),
            Caps::NONE,
        );
    }
    let lane_r = m.r(x, hy1 + 14.0, w, 4.0 * 20.0);
    if ui.rect_contains_pointer(lane_r) {
        hint::set_text(
            ui.ctx(),
            frame::tr("face.culmen.lanes"),
            frame::tr("max.lane_tip"),
            Caps::NONE,
        );
    }
}

/// The title row's legend, right-aligned: the ceiling, the brickwall now, the true peak
/// now, the input and the output, each with its swatch.
#[allow(clippy::too_many_arguments)]
fn legend(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &CulmenInk,
    buf: &mut String,
    ceiling: f32,
    wall: f32,
    peak: f32,
) {
    let (x, y, w, _) = HIST;
    let k = m.k;
    let words = sans(11.0, p.v_ink, Weight::Regular);
    let mut lx = x + w - 16.0;
    // (swatch: 0 a dashed line, 1 a fill, 2 none, 3 a line)
    let items: [(u8, Color32, &str, Option<f32>); 5] = [
        (0, p.ceil_line, "fx.max.ceiling", Some(ceiling)),
        (1, p.red, "max.card.brickwall", Some(-wall.max(0.0))),
        (2, p.v_ink, "max.tp_max", Some(peak.max(-99.9))),
        (3, p.inc, "max.input", None),
        (1, p.outc, "max.monitor.0", None),
    ];
    for (kind, col, key, v) in items {
        buf.clear();
        buf.push_str(frame::tr(key));
        if let Some(v) = v {
            let _ = write!(buf, " {} dB", Signed(v, 1));
        }
        let lw = text_w(b, s, m, &words, Src::Str(buf));
        words.put(
            b,
            s,
            m,
            (lx, y + 21.0),
            lw + 4.0,
            Align2::RIGHT_CENTER,
            Src::Str(buf),
        );
        lx -= lw + 8.0;
        match kind {
            2 => {
                lx -= 10.0;
                continue;
            }
            0 => b.dashed(
                &[m.p(lx - 16.0, y + 17.0), m.p(lx, y + 17.0)],
                2.0 * k,
                col,
                4.0 * k,
                3.0 * k,
            ),
            3 => b.segment(
                m.p(lx - 16.0, y + 17.0),
                m.p(lx, y + 17.0),
                2.0 * k,
                col,
                false,
            ),
            _ => b.rrect(
                m.r(lx - 14.0, y + 12.0, 14.0, 9.0),
                2.0 * k,
                Fill::Solid(with_alpha(col, 0.8)),
            ),
        }
        lx -= 16.0 + 18.0;
    }
}

/// A lane per band under the plot: what each took (under its line) or lifted, its name and
/// its gain now at the left.
#[allow(clippy::too_many_arguments)]
fn lanes(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &CulmenInk,
    ms: &MaxSettings,
    buf: &mut String,
    bands: &[[f32; 4]],
    (gx0, gx1, ly): (f32, f32, f32),
    dx: f32,
) {
    let (x, _, _, _) = HIST;
    let k = m.k;
    let n = bands.len();
    let mut pts = [Pos2::ZERO; HISTORY / JOIN];
    for band in 0..4 {
        let cy = ly + band as f32 * 20.0;
        let used = ms.band_in_use(band);
        let col = band_ink(p, band);
        b.hline(
            m.p(gx0, 0.0).x,
            m.p(gx1, 0.0).x,
            m.p(0.0, cy).y,
            k,
            p.vgrid_hi,
        );
        let ink = if used { col } else { p.v_dim };
        let name = Src::Key(BAND_NAMES[band]);
        summit::fit_caps(b, s, m, 11.0, ink, 0.1, Weight::SemiBold, name, 44.0).put(
            b,
            s,
            m,
            (x + 16.0, cy + 4.0),
            48.0,
            Align2::LEFT_CENTER,
            name,
        );
        buf.clear();
        if used {
            let now = bands.last().map_or(0.0, |g| g[band]);
            let _ = write!(buf, "{}", Lane(now));
        } else {
            buf.push('\u{2014}');
        }
        sans(11.0, p.v_ink, Weight::Regular).put(
            b,
            s,
            m,
            (gx0 - 8.0, cy + 4.0),
            40.0,
            Align2::RIGHT_CENTER,
            Src::Str(buf),
        );
        if used && n > 1 {
            for (i, g) in bands.iter().enumerate() {
                let xx = gx1 - (n - 1 - i) as f32 * dx;
                pts[i] = m.p(xx, cy - (g[band] * LANE_PX).clamp(-9.0, 9.0));
            }
            b.polyline(&pts[..n], 1.3 * k, col);
        }
    }
}
