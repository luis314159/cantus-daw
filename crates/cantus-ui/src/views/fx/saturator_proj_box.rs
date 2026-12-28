//! The projection's two windows (`saturator_proj.rs`): the transfer drawn as the textbook
//! draws it — the input sine under the curve, the curve, the output to its right, the peaks
//! projected through it — with today's readings and, with the *Curve* model, the drawn
//! curve's handles and tools; and the harmonics measured through the real DSP in their own
//! VFD, with the oversampling, its filters and the test's level under it.

use super::super::board::Map;
use super::super::host::FxHost;
use super::super::{canvas, controls, frame};
use super::curve::{self, Grab};
use super::harm::{self, Harmonics};
use super::proj::{
    cond, mono, plus, sans, seg, seg_param, signed, text_w, value, vfd, Hits, Now, BLACK, WHITE,
};
use super::{State, CHAR_KEYS, CHAR_WORDS, MODEL_HOW, MODEL_KEYS, MODEL_WORDS, TEST_LEVELS};
use crate::kit::color::{ensure_contrast_all, mix, with_alpha};
use crate::kit::hint::{self, Caps};
use crate::kit::skin::boards::FervorInk;
use crate::kit::text::Src;
use crate::kit::{with_brush, Brush, Fill, Style};
use cantus_dsp::fervor::{telemetry, Model, SatSettings};
use egui::{vec2, Align2, Color32, Pos2, Rect, Sense};

/// The curve's square, board points a side.
const SIDE: f32 = 200.0;

/// `src` with its first letter small (a model's words after its name and a colon).
fn small_first(src: &str, out: &mut String) {
    let mut c = src.chars();
    if let Some(f) = c.next() {
        out.extend(f.to_lowercase());
        out.push_str(c.as_str());
    }
}

/// A short arrow drawn after an axis's name: right from `(x, y)` (board, the word's middle),
/// or down.
fn arrow(b: &mut Brush, m: &Map, (x, y): (f32, f32), down: bool, ink: Color32) {
    let k = m.k;
    if down {
        b.segment(
            m.p(x + 3.0, y - 5.0),
            m.p(x + 3.0, y + 3.0),
            1.1 * k,
            ink,
            false,
        );
        b.polygon(
            &[
                m.p(x, y + 1.0),
                m.p(x + 6.0, y + 1.0),
                m.p(x + 3.0, y + 5.0),
            ],
            ink,
        );
    } else {
        b.segment(m.p(x, y), m.p(x + 8.0, y), 1.1 * k, ink, false);
        b.polygon(
            &[
                m.p(x + 7.0, y - 3.0),
                m.p(x + 11.0, y),
                m.p(x + 7.0, y + 3.0),
            ],
            ink,
        );
    }
}

/// A dashed line of board points, 1 pixel wide.
fn dashes(b: &mut Brush, m: &Map, a: Pos2, c: Pos2, ink: Color32) {
    let px = b.px();
    canvas::dashed(b, a, c, px, ink, 3.0 * m.k, 3.0 * m.k);
}

/// The transfer: the square with its grid and axes, the wire for scale, the curve, the input
/// sine under it (time running down), the output to its right (time running across), the
/// projections from each peak through the curve with the balls where they meet it; the
/// readings under the output; with the *Curve* model the handles and the tools. A drag on
/// the square drives (an analytic model) or edits (the drawn curve).
#[allow(clippy::too_many_arguments)]
pub(super) fn projection(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &FervorInk,
    tl: &[f32; 64],
    ss: &SatSettings,
    hits: &mut Hits,
) {
    let k = m.k;
    let (gx, gy, gw, gh) = (18.0, 98.0, 676.0, 318.0);
    hits.glass = m.r(gx, gy, gw, gh);
    let (cx0, cy0) = (gx + 46.0, gy + 20.0);
    let (ox0, ox1) = (cx0 + SIDE + 16.0, gx + gw - 14.0);
    let (iy0, iy1) = (cy0 + SIDE + 14.0, gy + gh - 10.0);
    let drawn_curve = ss.model == Model::Curve;
    let peak = st.proj.drawn_peak(st.test_level);
    let xr = st.proj.span(peak, drawn_curve);
    let square = m.r(cx0, cy0, SIDE, SIDE);
    hits.square = square;
    st.curve_rect = Some(square);
    let cmap = curve::Map { rect: square };
    let Some(drawn) = st.curve.as_ref() else {
        return;
    };
    let f = |x: f32| drawn.at(x);
    // The output's span: what the curve reaches over the input's, never less than the input's
    // (the wire fits), in steps of 0.05; the drawn curve's editor keeps today's ±1.25.
    let yr = if drawn_curve {
        curve::Y_SPAN
    } else {
        let most = (0..=48)
            .map(|i| f(-xr + 2.0 * xr * i as f32 / 48.0).abs())
            .fold(xr, f32::max);
        ((most / 0.05).ceil() * 0.05).max(0.25)
    };
    let sx = |v: f32| cx0 + SIDE * (v.clamp(-xr, xr) + xr) / (2.0 * xr);
    let sy = |v: f32| cy0 + SIDE * (yr - v.clamp(-yr, yr)) / (2.0 * yr);
    // Everything drawn from the curve, before the gestures may change it.
    let curve_pts: Vec<Pos2> = (0..=240)
        .map(|i| {
            let x = -xr + 2.0 * xr * i as f32 / 240.0;
            m.p(sx(x), sy(f(x)))
        })
        .collect();
    let as_drawn: Option<Vec<Pos2>> =
        (drawn_curve && (ss.total_drive_db() > 0.0 || ss.bias != 0.0)).then(|| {
            (0..=160)
                .map(|i| {
                    let x = -1.0 + 2.0 * i as f32 / 160.0;
                    m.p(sx(x), sy(ss.curve.eval(x)))
                })
                .collect()
        });
    let input: Vec<Pos2> = (0..=120)
        .map(|i| {
            let ph = std::f32::consts::TAU * i as f32 / 120.0;
            m.p(sx(peak * ph.sin()), iy0 + (iy1 - iy0) * i as f32 / 120.0)
        })
        .collect();
    let output: Vec<Pos2> = (0..=240)
        .map(|i| {
            let ph = std::f32::consts::TAU * 2.0 * i as f32 / 240.0;
            m.p(ox0 + (ox1 - ox0) * i as f32 / 240.0, sy(f(peak * ph.sin())))
        })
        .collect();
    let outs = [f(peak), f(-peak)];
    // From each peak of the input (a quarter and three quarters down) up to the curve and
    // across to the output's peak (an eighth and three eighths across).
    let proj: Vec<(Pos2, Pos2, Pos2)> = [(1.0f32, 0.25f32), (-1.0, 0.75)]
        .iter()
        .zip(outs)
        .map(|(&(sign, tq), out)| {
            let from = m.p(sx(sign * peak), iy0 + (iy1 - iy0) * tq);
            let ball = m.p(sx(sign * peak), sy(out));
            let to = m.p(ox0 + (ox1 - ox0) * tq * 0.5, sy(out));
            (from, ball, to)
        })
        .collect();
    let handles = if drawn_curve {
        curve::handle_points(drawn, &cmap)
    } else {
        Vec::new()
    };
    let resp = ui.interact(
        square.expand(10.0 * k),
        ui.id().with("proj-square"),
        Sense::click_and_drag(),
    );
    let hover = controls::hover_in(ui, square.expand(10.0 * k));
    let near = hover.and_then(|q| curve::nearest(&handles, q, curve::NEAR * s.k));
    if peak > 1e-4 {
        hits.balls = [proj[0].1, proj[1].1];
    }
    st.proj.now = Now {
        peak,
        heard: st.proj.ever(),
        xr,
        yr,
        out: outs,
        bars: st.proj.now.bars,
    };

    with_brush(&ui.painter_at(hits.glass.expand(5.0 * k)), |b| {
        vfd(b, m, p, (gx, gy, gw, gh));
        let px = b.px();
        // The grid: thirds of the input across, halves (or quarters) of the output up.
        for t in [-2.0f32, -1.0, 1.0, 2.0] {
            let x = m.p(sx(xr * t / 3.0), 0.0).x;
            b.vline(
                b.snap_mid(x),
                m.p(0.0, cy0).y,
                m.p(0.0, cy0 + SIDE).y,
                px,
                p.vgrid,
            );
        }
        let step = if yr > 0.9 { 0.5 } else { 0.25 };
        let mut v = step;
        while v < yr - 1e-3 {
            for y in [sy(v), sy(-v)] {
                let y = b.snap_mid(m.p(0.0, y).y);
                b.hline(m.p(cx0, 0.0).x, m.p(cx0 + SIDE, 0.0).x, y, px, p.vgrid);
                b.hline(m.p(ox0, 0.0).x, m.p(ox1, 0.0).x, y, px, p.vgrid);
            }
            v += step;
        }
        let o = m.p(sx(0.0), sy(0.0));
        b.vline(
            b.snap_mid(o.x),
            m.p(0.0, cy0).y,
            m.p(0.0, iy1).y,
            px,
            p.vgrid_hi,
        );
        b.hline(
            m.p(cx0, 0.0).x,
            m.p(ox1, 0.0).x,
            b.snap_mid(o.y),
            px,
            p.vgrid_hi,
        );
        b.rrect_stroke(square, 2.0 * k, px, p.vgrid_hi);
        // The names: the window's, and each axis once at its own end.
        cond(11.5, p.v_dim, 0.12).put(
            b,
            s,
            m,
            (gx + 10.0, gy + 16.0),
            140.0,
            Align2::LEFT_CENTER,
            Src::Key("sat.card.curve"),
        );
        let ax = cond(11.0, p.v_dim, 0.08);
        let ctx = b.ctx().clone();
        let w_out = text_w(&ctx, s, m, &ax, Src::Key("sat.axis.out"));
        ax.put(
            b,
            s,
            m,
            (ox0 + 4.0, cy0 + 12.0),
            90.0,
            Align2::LEFT_CENTER,
            Src::Key("sat.axis.out"),
        );
        arrow(
            b,
            m,
            (ox0 + 4.0 + w_out.min(90.0) + 6.0, cy0 + 8.0),
            false,
            p.v_dim,
        );
        let w_in = text_w(&ctx, s, m, &ax, Src::Key("sat.axis.in"));
        ax.put(
            b,
            s,
            m,
            (gx + 10.0, iy0 + 10.0),
            // Room for Spanish «ENTRA» whole (34 cut it).
            56.0,
            Align2::LEFT_CENTER,
            Src::Key("sat.axis.in"),
        );
        arrow(
            b,
            m,
            (gx + 10.0 + w_in.min(56.0) + 4.0, iy0 + 6.0),
            true,
            p.v_dim,
        );
        // The wire, faint, for scale.
        let w = xr.min(yr);
        canvas::dashed(
            b,
            m.p(sx(-w), sy(-w)),
            m.p(sx(w), sy(w)),
            px,
            p.dry,
            3.0 * k,
            4.0 * k,
        );
        // The curve (in Night with the kit's glow), the drawn curve thin under it.
        if let Some(d) = &as_drawn {
            b.polyline(d, 1.2 * k, with_alpha(p.v_ink, 0.45));
        }
        if p.glow > 0.0 {
            b.glow_polyline(
                &curve_pts,
                2.4 * k,
                p.orange,
                with_alpha(p.orange, 0.3),
                p.glow * 1.4 * k,
            );
        } else {
            b.polyline(&curve_pts, 2.4 * k, p.orange);
        }
        if peak > 1e-4 {
            b.polyline(&input, 2.0 * k, p.yellow);
            b.polyline(&output, 2.2 * k, p.orange);
            let dash = with_alpha(p.v_ink, 0.6);
            for (from, ball, to) in &proj {
                dashes(b, m, *from, *ball, dash);
                dashes(b, m, *ball, *to, dash);
                b.circle(*ball, 5.5 * k, Fill::Solid(p.vfd));
                b.circle_stroke(*ball, 5.5 * k, 1.8 * k, p.v_ink);
            }
        }
        // The drawn curve's handles.
        for h in &handles {
            let lit = near.is_some_and(|n| n.grab == h.grab);
            let c = if lit { p.v_ink } else { p.orange };
            match h.grab {
                Grab::Point(_) => b.circle(h.at, if lit { 6.5 } else { 5.0 } * k, Fill::Solid(c)),
                Grab::End(_) => b.rect(
                    b.snap_rect(Rect::from_center_size(h.at, vec2(10.0, 10.0) * k)),
                    Fill::Solid(c),
                ),
                Grab::Tension { .. } => {
                    let r = if lit { 5.0 } else { 3.5 } * k;
                    b.polygon(
                        &[
                            h.at + vec2(0.0, -r),
                            h.at + vec2(r, 0.0),
                            h.at + vec2(0.0, r),
                            h.at + vec2(-r, 0.0),
                        ],
                        with_alpha(c, 0.85),
                    );
                }
                Grab::Drive { .. } => {}
            }
        }
    });
    readings(st, ui, s, m, p, tl, ss, (ox0 + 4.0, iy0 + 14.0, ox1));
    if drawn_curve {
        tools(host, ui, s, m, p, (ox0 + 4.0, iy0 + 44.0), hits);
    } else {
        hits.sym = Rect::NOTHING;
        hits.shapes = Rect::NOTHING;
    }
    curve::interact(host, st, ui, &resp, &cmap, &handles, ss, drawn_curve, s.k);
    if resp.hovered() {
        let what = if drawn_curve {
            "sat.curve_tip"
        } else {
            "face.fervor.drive_tip"
        };
        hint::set_text(
            ui.ctx(),
            frame::tr("sat.card.curve"),
            frame::tr(what),
            Caps::NONE,
        );
    }
}

/// Under the output: the drive the curve sees, the level match's gain and where the input
/// peaks (held when the sound stops; a dash before any is heard); then what the model is and
/// what its character does now, in words (the drawn curve's tools take their place).
#[allow(clippy::too_many_arguments)]
fn readings(
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &FervorInk,
    tl: &[f32; 64],
    ss: &SatSettings,
    (rx, ry, right): (f32, f32, f32),
) {
    let gain = if ss.auto_gain {
        tl[telemetry::MATCH]
    } else {
        0.0
    };
    let peak_in = st.proj.peak_in();
    let buf = &mut st.proj.buf;
    let mut texts = [String::new(), String::new(), String::new()];
    plus(ss.total_drive_db(), 1, &mut texts[0]);
    texts[0].push_str(" dB");
    plus(gain, 1, &mut texts[1]);
    texts[1].push_str(" dB");
    match peak_in {
        Some(db) if db > -119.0 => {
            signed(db, 1, &mut texts[2]);
            texts[2].push_str(" dBFS");
        }
        _ => texts[2].push('\u{2014}'),
    }
    let model = ss.model.index();
    buf.clear();
    buf.push_str(frame::tr(MODEL_KEYS[model]));
    buf.push_str(": ");
    small_first(frame::tr(MODEL_WORDS[model]), buf);
    buf.push_str(" \u{b7} ");
    small_first(frame::tr(MODEL_HOW[model]), buf);
    let mut second = String::new();
    if ss.model != Model::Curve {
        second.push_str(frame::tr(CHAR_KEYS[model]));
        second.push(' ');
        signed(ss.character * 100.0, 0, &mut second);
        second.push_str("\u{a0}%: ");
        small_first(frame::tr(CHAR_WORDS[model]), &mut second);
    }
    let first = buf.as_str();
    with_brush(ui.painter(), |b| {
        for (i, (key, text)) in ["fx.sat.drive", "sat.match", "sat.peak_in"]
            .iter()
            .zip(&texts)
            .enumerate()
        {
            let x = rx + i as f32 * 132.0;
            cond(11.0, p.v_dim, 0.08).put(
                b,
                s,
                m,
                (x, ry),
                126.0,
                Align2::LEFT_CENTER,
                Src::Key(key),
            );
            value(
                b,
                s,
                m,
                (x, ry + 18.0),
                text,
                13.0,
                (p.v_ink, p.v_dim),
                egui::Align::Min,
            );
        }
        if ss.model != Model::Curve {
            sans(11.5, p.orange_hi).put(
                b,
                s,
                m,
                (rx, ry + 44.0),
                right - rx,
                Align2::LEFT_CENTER,
                Src::Str(first),
            );
            sans(11.5, p.v_dim).put(
                b,
                s,
                m,
                (rx, ry + 61.0),
                right - rx,
                Align2::LEFT_CENTER,
                Src::Str(&second),
            );
        }
    });
}

/// The drawn curve's tools under the readings: mirrored or not (a bat), the ready-made
/// curves (a menu), how many points are used.
fn tools(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &FervorInk,
    (x, y): (f32, f32),
    hits: &mut Hits,
) {
    hits.sym = super::proj::bat_param(
        host,
        ui,
        s,
        m,
        p,
        (x, y, 128.0, 24.0),
        "c.sym",
        Src::Key("fx.sat.c.sym"),
        "sat.curve_tip",
    );
    // The ready-made curves: a menu box, its list under it while open.
    let (mx, mw) = (x + 136.0, 150.0);
    let r = m.r(mx, y, mw, 24.0);
    hits.shapes = r;
    let name = frame::tr("sat.shapes");
    let id = ui.id().with("proj-shapes");
    let resp = ui.interact(r, id, Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, name));
    let open_id = id.with("open");
    let mut open = ui.data(|d| d.get_temp::<bool>(open_id)).unwrap_or(false);
    if resp.clicked() {
        open = !open;
    }
    if resp.hovered() {
        hint::set_text(ui.ctx(), name, frame::tr("sat.shapes_tip"), Caps::NONE);
    }
    let hot = resp.hovered() || open;
    let used = cantus_core::fx::saturator::point_keys()
        .iter()
        .filter(|k| host.spec().get(k[0]) >= 0.5)
        .count();
    let count = frame::tr("sat.points").replace("{n}", &used.to_string());
    with_brush(ui.painter(), |b| {
        let k = m.k;
        let face = if hot {
            mix(p.key, WHITE, if p.light { 0.3 } else { 0.06 })
        } else {
            p.key
        };
        b.rrect(
            r,
            4.0 * k,
            Fill::V(mix(face, WHITE, 0.1), mix(face, BLACK, 0.2)),
        );
        b.rrect_stroke(r, 4.0 * k, 0.8 * k, if open { p.acc } else { p.edge });
        sans(12.0, p.key_ink).put(
            b,
            s,
            m,
            (mx + 10.0, y + 16.5),
            mw - 30.0,
            Align2::LEFT_CENTER,
            Src::Str(name),
        );
        let (cx, cy) = (mx + mw - 13.0, y + 12.0);
        b.polyline(
            &[
                m.p(cx - 4.0, cy - 2.0),
                m.p(cx, cy + 2.5),
                m.p(cx + 4.0, cy - 2.0),
            ],
            1.5 * k,
            p.key_ink,
        );
        sans(11.5, p.v_dim).put(
            b,
            s,
            m,
            (mx + mw + 10.0, y + 16.0),
            110.0,
            Align2::LEFT_CENTER,
            Src::Str(&count),
        );
    });
    // The list closes itself on a choice or a click elsewhere.
    ui.data_mut(|d| d.insert_temp(open_id, open));
    if open {
        let items: Vec<_> = super::SHAPES
            .iter()
            .map(|(key, _)| frame::action(Src::Key(key)))
            .collect();
        let at = controls::Anchor {
            at: r.left_bottom(),
            field: r,
        };
        if let Some(i) = controls::list(ui, s, id, at, 200.0, &items) {
            super::apply_shape(host, i);
        }
    }
}

/// The harmonics' VFD: the readings in its head (THD, even over odd, aliasing), the test
/// tone, the spectrum on a log axis with the harmonics as bars (the fundamental cream, even
/// orange, odd the filament's yellow) and what lands between them in red; under it the
/// oversampling, its filters (only with oversampling) and the test's level.
#[allow(clippy::too_many_arguments)]
pub(super) fn harmonics(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &FervorInk,
    ss: &SatSettings,
    hits: &mut Hits,
) {
    let (gx, gy, gw, gh) = (718.0, 78.0, 356.0, 266.0);
    let (px0, px1, py0, py1) = (gx + 40.0, gx + gw - 10.0, gy + 48.0, gy + gh - 22.0);
    let plot = Rect::from_min_max(m.p(px0, py0), m.p(px1, py1));
    hits.harm = plot;
    let level = st.test_level.min(TEST_LEVELS.len() - 1);
    let mut bars = 0;
    if let Some(h) = st.harmonics.as_ref() {
        with_brush(
            &ui.painter_at(m.r(gx - 5.0, gy - 5.0, gw + 10.0, gh + 10.0)),
            |b| {
                vfd(b, m, p, (gx, gy, gw, gh));
                bars = spectrum(b, s, m, p, h, (px0, px1, py0, py1));
                head(b, s, m, p, h, (gx, gy, gw), level);
                // The axes' numbers: every 40 dB, the floor; 100 Hz, 1 kHz, 10 kHz.
                let yd = |d: f32| py0 + (py1 - py0) * (-d / 140.0).clamp(0.0, 1.0);
                let xf =
                    |f: f32| px0 + (px1 - px0) * (f / 50.0).log10() / (20_000.0f32 / 50.0).log10();
                let mut word = String::new();
                for d in (0..=7).map(|i| -20.0 * i as f32) {
                    if d % 40.0 == 0.0 || d == -140.0 {
                        word.clear();
                        signed(d, 0, &mut word);
                        mono(11.0, p.v_dim).put(
                            b,
                            s,
                            m,
                            (px0 - 5.0, yd(d) + 4.0),
                            34.0,
                            Align2::RIGHT_CENTER,
                            Src::Str(&word),
                        );
                    }
                }
                for (hz, w) in [(100.0f32, "100"), (1_000.0, "1k"), (10_000.0, "10k")] {
                    mono(11.0, p.v_dim).put(
                        b,
                        s,
                        m,
                        (xf(hz), gy + gh - 7.0),
                        40.0,
                        Align2::CENTER_CENTER,
                        Src::Str(w),
                    );
                }
            },
        );
    }
    st.proj.now.bars = bars;
    let resp = ui.interact(plot, ui.id().with("proj-harm"), Sense::hover());
    if resp.hovered() {
        hint::set_text(
            ui.ctx(),
            frame::tr("sat.card.harmonics"),
            frame::tr("sat.harm_tip"),
            Caps::NONE,
        );
    }
    // The measure's settings: the oversampling, its filters' phase, the test's level.
    let os = [
        Src::Key("sat.os.0"),
        Src::Key("sat.os.1"),
        Src::Key("sat.os.2"),
        Src::Key("sat.os.3"),
    ];
    seg_param(
        host,
        ui,
        s,
        m,
        p,
        (718.0, 354.0, 176.0, 26.0),
        &os,
        ("os", 12.0),
        true,
        &mut hits.os,
    );
    let ph = [Src::Key("sat.phase_short.0"), Src::Key("sat.phase_short.1")];
    seg_param(
        host,
        ui,
        s,
        m,
        p,
        (902.0, 354.0, 172.0, 26.0),
        &ph,
        ("phase", 12.0),
        ss.oversampling > 1,
        &mut hits.phase,
    );
    test_keys(st, ui, s, m, p, hits);
}

/// The grid and the spectrum: what lies between the harmonics, column by column, in red;
/// the harmonics as bars with their numbers. How many bars it drew.
fn spectrum(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &FervorInk,
    h: &Harmonics,
    (px0, px1, py0, py1): (f32, f32, f32, f32),
) -> usize {
    let k = m.k;
    let px = b.px();
    let (f_lo, f_hi) = (50.0f32, 20_000.0f32);
    let yd = |d: f32| py0 + (py1 - py0) * (-d / 140.0).clamp(0.0, 1.0);
    let xf = |f: f32| px0 + (px1 - px0) * (f.max(f_lo) / f_lo).log10() / (f_hi / f_lo).log10();
    for d in (0..=7).map(|i| -20.0 * i as f32) {
        let y = b.snap_mid(m.p(0.0, yd(d)).y);
        b.hline(m.p(px0, 0.0).x, m.p(px1, 0.0).x, y, px, p.vgrid);
    }
    for hz in [100.0f32, 1_000.0, 10_000.0] {
        let x = b.snap_mid(m.p(xf(hz), 0.0).x);
        b.vline(x, m.p(0.0, py0).y, m.p(0.0, py1).y, px, p.vgrid);
    }
    // What lies between the harmonics, in a red that reads on the glass.
    let red = ensure_contrast_all(s.t.danger, &[p.vfd, p.vfd_hi], 3.0);
    let bin_hz = harm::SR / harm::N as f32;
    let cols = ((px1 - px0) / 2.0).max(8.0) as usize;
    let mut prev: Option<Pos2> = None;
    for c in 0..cols {
        let fa = f_lo * (f_hi / f_lo).powf(c as f32 / cols as f32);
        let fb = f_lo * (f_hi / f_lo).powf((c + 1) as f32 / cols as f32);
        let b0 = (fa / bin_hz) as usize;
        let b1 = ((fb / bin_hz) as usize).max(b0 + 1).min(h.spectrum.len());
        let mut top = harm::FLOOR_DB;
        for bin in b0..b1 {
            if !h.harmonic[bin] && bin > harm::LOBE {
                top = top.max(h.spectrum[bin]);
            }
        }
        let q = m.p(xf(fa), yd(top));
        if top > harm::FLOOR_DB + 1.0 {
            if let Some(o) = prev {
                b.segment(o, q, 1.2 * k, with_alpha(red, 0.9), false);
            }
            b.rect(
                Rect::from_min_max(q, m.p(xf(fb), py1)),
                Fill::Solid(with_alpha(red, 0.18)),
            );
            prev = Some(q);
        } else {
            prev = None;
        }
    }
    // The harmonics.
    let f0 = harm::f0();
    let cream = mix(p.v_ink, WHITE, 0.3);
    let mut bars = 0;
    let mut word = String::new();
    for (i, db) in h.harm.iter().enumerate() {
        let n = i + 1;
        let hz = f0 * n as f32;
        if hz >= f_hi || *db <= harm::FLOOR_DB + 1.0 {
            continue;
        }
        let col = if n == 1 {
            cream
        } else if n % 2 == 0 {
            p.orange
        } else {
            p.yellow
        };
        let x = xf(hz);
        b.rrect(
            Rect::from_min_max(m.p(x - 2.5, yd(*db)), m.p(x + 2.5, py1)),
            k,
            Fill::Solid(col),
        );
        bars += 1;
        if n <= 8 && *db > -120.0 {
            word.clear();
            word.push_str(&n.to_string());
            // Over its bar; a bar that reaches the top (the fundamental at 0 dB) has its
            // number beside it, under the top line, which would otherwise run through it.
            let over = yd(*db) - 5.0;
            let (at, align) = if over - 6.0 < py0 {
                ((x + 4.5, yd(*db).max(py0) + 9.0), Align2::LEFT_CENTER)
            } else {
                ((x, over), Align2::CENTER_CENTER)
            };
            mono(11.0, p.v_ink).put(b, s, m, at, 16.0, align, Src::Str(&word));
        }
    }
    bars
}

/// The VFD's head: THD, even over odd and the aliasing, spaced by their words' widths; the
/// test tone on the right under them.
fn head(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &FervorInk,
    h: &Harmonics,
    (gx, gy, gw): (f32, f32, f32),
    level: usize,
) {
    let ctx = b.ctx().clone();
    let red = ensure_contrast_all(s.t.danger, &[p.vfd, p.vfd_hi], 4.5);
    let mut thd = String::new();
    signed(h.thd_pct, 2, &mut thd);
    thd.push_str(" %");
    let mut eo = String::new();
    plus(h.even_odd_db, 1, &mut eo);
    eo.push_str(" dB");
    let mut al = String::new();
    signed(h.alias_db.max(harm::FLOOR_DB), 0, &mut al);
    al.push_str(" dB");
    let alias_ink = if h.alias_db > -80.0 { red } else { p.v_ink };
    let mut x = gx + 10.0;
    let y = gy + 18.0;
    for (key, text, ink) in [
        ("sat.thd", &thd, p.v_ink),
        ("sat.even_odd", &eo, p.v_ink),
        ("sat.alias", &al, alias_ink),
    ] {
        let w = cond(11.0, p.v_dim, 0.08);
        let tw = text_w(&ctx, s, m, &w, Src::Key(key));
        w.put(
            b,
            s,
            m,
            (x, y),
            tw + 4.0,
            Align2::LEFT_CENTER,
            Src::Key(key),
        );
        x = value(
            b,
            s,
            m,
            (x + tw + 6.0, y),
            text,
            12.0,
            (ink, p.v_dim),
            egui::Align::Min,
        ) + 16.0;
    }
    let mut lvl = String::new();
    signed(TEST_LEVELS[level], 0, &mut lvl);
    lvl.push_str("\u{a0}dBFS");
    let mut hz = String::new();
    let _ = std::fmt::Write::write_fmt(&mut hz, format_args!("{:.0}\u{a0}Hz", harm::f0()));
    let test = frame::tr("face.fervor.test_at")
        .replace("{f}", &hz)
        .replace("{l}", &lvl);
    sans(11.0, p.v_dim).put(
        b,
        s,
        m,
        (gx + gw - 10.0, gy + 36.0),
        gw - 20.0,
        Align2::RIGHT_CENTER,
        Src::Str(&test),
    );
}

/// The test tone's level as keys (the editor's own choice, not a parameter): «Test», then
/// −18, −12, −6, 0 dB.
fn test_keys(
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &FervorInk,
    hits: &mut Hits,
) {
    // The keys 6 points right of the board's 758: Spanish «Prueba» whole before them.
    let (x, y, w, h) = (764.0, 386.0, 310.0, 26.0);
    const KEYS: [&str; 4] = ["sat.test.0", "sat.test.1", "sat.test.2", "sat.test.3"];
    let words: [String; 4] = std::array::from_fn(|i| frame::tr(KEYS[i]).replace('-', "\u{2212}"));
    let labels: [Src<'_>; 4] = std::array::from_fn(|i| Src::Str(words[i].as_str()));
    let name = frame::tr("sat.tone_at");
    let cw = w / 4.0;
    let mut hover = None;
    for (i, slot) in hits.test.iter_mut().enumerate() {
        let r = m.r(x + i as f32 * cw, y, cw, h);
        *slot = r;
        let resp = ui.interact(r, ui.id().with(("proj-test", i)), Sense::click());
        resp.widget_info(|| {
            egui::WidgetInfo::selected(
                egui::WidgetType::RadioButton,
                true,
                i == st.test_level,
                name,
            )
        });
        if resp.hovered() {
            hover = Some(i);
            hint::set_text(ui.ctx(), name, frame::tr("sat.test_tip"), Caps::NONE);
        }
        if resp.clicked() {
            st.test_level = i;
        }
    }
    let now = st.test_level.min(3);
    with_brush(ui.painter(), |b| {
        sans(11.5, p.dim).put(
            b,
            s,
            m,
            (718.0, 402.0),
            44.0,
            Align2::LEFT_CENTER,
            Src::Key("sat.tone_at"),
        );
        seg(
            b,
            s,
            m,
            p,
            (x, y, w, h),
            &labels,
            Some(now),
            &[],
            hover,
            12.0,
        );
    });
}
