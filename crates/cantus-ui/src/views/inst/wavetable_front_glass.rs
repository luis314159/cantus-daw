//! The frame face's glass: the chosen oscillator's table in perspective with the cycle that
//! sounds pulled out to the front (or its frames laid flat, 2D); with Partes, its partials
//! where they sound; with Grana, its grains over time — each over its own bar (the table's
//! menu, the legend, the view's switch) and with its pane in front.

use super::strip::{frame_of, frames_of, live_pos, menu_field};
use super::{fitted, head_words, line, mono, press, put, sans, tw, Cx, Face, Picture};
use crate::app::CantusApp;
use crate::i18n::{t, tf};
use crate::kit::color::{mix, with_alpha};
use crate::kit::text::Src;
use crate::kit::{focus_ring, with_brush, Brush, Fill, State};
use cantus_core::NativeSpec;
use cantus_dsp::unda::osc::{display_cycle, WarpSlot};
use cantus_dsp::unda::Table;
use egui::{Align2, Color32, Pos2, Sense};

/// The glass on the board (its outer corners).
pub(super) const GLASS: (f32, f32, f32, f32) = (220.0, 34.0, 1028.0, 390.0);
const GX0: f32 = 220.0;
const GX1: f32 = 1028.0;
const GY0: f32 = 36.0;
/// The table in perspective: the front frame's left edge and width, each frame's step back
/// (right and up), the front axis, the waves' height.
const TX: f32 = 246.0;
const TW: f32 = 548.0;
const DX: f32 = 8.6;
const TY: f32 = 245.0;
const DY: f32 = 6.0;
const AMP: f32 = 40.0;
/// The pane in front: its span, its axis, its half height.
const PX0: f32 = 250.0;
const PX1: f32 = 998.0;
const PYC: f32 = 335.0;
const PA: f32 = 34.0;
/// Points drawn per cycle.
const POINTS: usize = 192;

fn key(o: usize, field: &str) -> String {
    format!("osc{}.{field}", o + 1)
}

/// A point of the table: depth `d` (0 the front … 24 the back), phase `u`, level `v`; the
/// far frames a little narrower and lower.
fn place(d: f32, u: f32, v: f32) -> (f32, f32) {
    let w = TW * (1.0 - 0.0045 * d);
    (
        TX + d * DX + u * w,
        TY - d * DY - v * AMP * (1.0 - 0.006 * d),
    )
}

/// The cycle at `pos` after `warps`, `POINTS` long, scaled by `peak` (its own peak when
/// `None`); and that peak.
fn cycle(table: &Table, pos: f32, warps: &[WarpSlot; 2], peak: Option<f32>) -> (Vec<f32>, f32) {
    // POINTS − 1 phases across the cycle, then its first again: a cycle closes on itself.
    let mut out = vec![0.0f32; POINTS - 1];
    display_cycle(table, pos, warps, &mut out);
    out.push(out[0]);
    let pk = peak.unwrap_or_else(|| out.iter().fold(1e-6f32, |m, v| m.max(v.abs())));
    out.iter_mut().for_each(|v| *v /= pk);
    (out, pk)
}

/// Partes: each partial's ratio to the fundamental (where stretch puts it) and its level
/// (the frame's magnitude with tilt and odd / even, the loudest at 1), as the engine plays
/// them (`wavetable_engines::draw_partes`' law).
pub(super) fn partials(table: &Table, spec: &NativeSpec, o: usize) -> Vec<(f32, f32)> {
    use cantus_dsp::unda::table::HARMONICS;
    let g = |f: &str| spec.get(&key(o, f));
    let count = (g("partials").round() as usize).clamp(1, HARMONICS.min(256));
    let (tilt, oe, stretch) = (g("tilt"), g("oddeven"), g("stretch"));
    let frame = (g("pos").clamp(0.0, 1.0) * (table.frames().max(1) - 1) as f32).round() as usize;
    let amp = |k: usize| {
        let (a, b) = table.partial(frame, k);
        let kk = (k + 1) as f32;
        let tilt_g = 10f32.powf(tilt * kk.log2() / 20.0);
        let oe_g = if k == 0 {
            1.0
        } else if (k + 1) % 2 == 1 {
            1.0 - oe.max(0.0)
        } else {
            1.0 + oe.min(0.0)
        };
        (a * a + b * b).sqrt() * tilt_g * oe_g
    };
    let levels: Vec<f32> = (0..count).map(amp).collect();
    let peak = levels.iter().fold(1e-9f32, |m, v| m.max(*v));
    levels
        .iter()
        .enumerate()
        .map(|(k, a)| (((k + 1) as f32).powf(1.0 + stretch), a / peak))
        .collect()
}

/// The pane in front (the board's `pane`): its frame and axis in `ink`, the curve `pts` (x
/// 0 … 1 across, v −1 … 1 up, or 0 … 1 from its floor when `floor`) filled toward its
/// axis, `before` dashed under it, its caption at its top right.
#[allow(clippy::too_many_arguments)]
fn pane(
    b: &mut Brush,
    cx: &Cx<'_>,
    pts: &[(f32, f32)],
    before: Option<&[(f32, f32)]>,
    ink: Color32,
    caption: &str,
    floor: bool,
) {
    let (s, m, p) = (cx.s, &cx.m, &cx.p);
    let k = m.k;
    let frame = m.r(
        PX0 - 14.0,
        PYC - PA - 7.0,
        PX1 - PX0 + 28.0,
        2.0 * PA + 14.0,
    );
    b.rrect(frame, 5.0 * k, Fill::Solid(mix(p.gl, ink, 0.07)));
    b.rrect_stroke(frame, 5.0 * k, k, ink);
    let (y0, h) = if floor {
        (PYC + PA, 2.0 * PA * 0.74)
    } else {
        (PYC, PA)
    };
    line(b, m, (PX0, y0), (PX1, y0), 1.0, mix(p.gl, ink, 0.30));
    let at = |(x, v): (f32, f32)| m.p(PX0 + x * (PX1 - PX0), y0 - v.clamp(-1.0, 1.0) * h);
    if let Some(bf) = before {
        let q: Vec<Pos2> = bf.iter().map(|q| at(*q)).collect();
        b.dashed(&q, 1.3 * k, p.gl_dim, 4.0 * k, 3.0 * k);
    }
    let q: Vec<Pos2> = pts.iter().map(|q| at(*q)).collect();
    b.area(&q, m.p(0.0, y0).y, with_alpha(ink, 0.16));
    b.polyline(&q, 2.6 * k, ink);
    let ctx = b.ctx().clone();
    let wd = fitted(
        &ctx,
        s,
        m,
        sans(11.5, ink, true),
        Src::Str(caption),
        PX1 - PX0 - 40.0,
    );
    put(
        b,
        s,
        m,
        wd,
        (PX1 + 8.0, PYC - PA + 7.0),
        PX1 - PX0,
        Align2::RIGHT_CENTER,
        caption,
    );
}

/// The bar over the glass: TABLE and its menu, the legend (each a line in its colour and its
/// words), the view's two-way switch at the right. Returns the switch's choice when clicked.
#[allow(clippy::too_many_arguments)]
fn bar(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    cx: &Cx<'_>,
    face: &mut Face,
    spec: &NativeSpec,
    o: usize,
    legend: &[(Color32, String)],
    (views, chosen): ([&str; 2], usize),
) -> Option<usize> {
    let ctx = ui.ctx().clone();
    let (s, m, p) = (cx.s, &cx.m, &cx.p);
    let k = m.k;
    let x = GX0 + 14.0;
    let table_word = t("unda.table");
    with_brush(ui.painter(), |b| {
        let wd = head_words(11.5, p.gl_dim);
        let w = tw(&ctx, s, m, &wd, Src::Str(&table_word));
        put(
            b,
            s,
            m,
            wd,
            (x, GY0 + 22.0),
            w + 6.0,
            Align2::LEFT_CENTER,
            &table_word,
        );
    });
    let name = super::super::osc_view::table_name(spec, o);
    let wt = key(o, "wt");
    let (asked, anchor) = menu_field(
        app,
        ui,
        cx,
        &mut face.hits,
        spec,
        (x + 48.0, GY0 + 8.0, 168.0),
        (&name, &table_word, &wt, "table"),
        true,
    );
    let now = spec.get(&wt).round().max(0.0) as usize;
    let n = cantus_core::inst::wavetable::TABLES.len();
    if asked.prev || asked.next {
        let i = if asked.prev {
            (now + n - 1) % n
        } else {
            (now + 1) % n
        };
        super::super::osc_view::pick_factory(app, cx.track, spec, o, i);
    }
    let id = egui::Id::new(("unda-front-tables", cx.track.0, o));
    if asked.open {
        super::super::parts::toggle_popup(ui, id);
    }
    if let Some(i) = super::super::osc_view::tables_menu(ui, id, anchor, s, spec, o) {
        super::super::osc_view::apply_table_pick(app, cx.track, spec, o, i);
    }
    // The view's switch: its segments as wide as the widest word needs.
    let words: Vec<String> = views.iter().map(|v| t(v)).collect();
    let cw = words
        .iter()
        .map(|w| tw(&ctx, s, m, &sans(11.5, p.gl_ink, true), Src::Str(w)) + 22.0)
        .fold(42.0f32, f32::max);
    let sx = GX1 - 12.0 - cw * 2.0;
    // The legend, from x 500 (or after the menu), kept clear of the switch.
    with_brush(ui.painter(), |b| {
        // From the board's 500, moved left (to the menu's end) when the words need it.
        let need: f32 = legend
            .iter()
            .map(|(_, w)| 40.0 + tw(&ctx, s, m, &sans(11.5, p.gl_ink, false), Src::Str(w)))
            .sum::<f32>()
            - 18.0;
        let mut lx = (sx - 16.0 - need).clamp(GX0 + 14.0 + 48.0 + 168.0 + 12.0, 500.0);
        for (col, word) in legend {
            let room = sx - 16.0 - (lx + 22.0);
            if room < 30.0 {
                break;
            }
            line(b, m, (lx, GY0 + 18.0), (lx + 16.0, GY0 + 18.0), 3.0, *col);
            // At the board's 11.5 always: from the menu's end the words have the room (the
            // longest, Spanish Grana's at frame 256, needs 375 of the 414).
            let wd = sans(11.5, p.gl_ink, false);
            put(
                b,
                s,
                m,
                wd,
                (lx + 22.0, GY0 + 22.0),
                room + 2.0,
                Align2::LEFT_CENTER,
                &super::nb(word),
            );
            lx += 40.0 + tw(&ctx, s, m, &wd, Src::Str(word));
        }
    });
    for (i, (col, word)) in legend.iter().enumerate() {
        let _ = col;
        face.hits.read(&format!("legend.{i}"), word.clone());
    }
    let h = 20.0;
    let mut picked = None;
    with_brush(ui.painter(), |b| {
        let r = m.r(sx, GY0 + 8.0, cw * 2.0, h);
        b.rrect(r, h * 0.5 * k, Fill::Solid(mix(p.gl, p.white, 0.05)));
        b.rrect_stroke(r, h * 0.5 * k, 0.9 * k, p.gl_edge);
    });
    for (i, word) in words.iter().enumerate() {
        let on = i == chosen;
        let seg = m.r(sx + i as f32 * cw, GY0 + 8.0, cw, h);
        let resp = press(
            ui,
            egui::Id::new(("unda-front-view", cx.track.0, o, i)),
            seg,
            &t("face.unda.view"),
            &format!("{word} \u{b7} {}", t("face.unda.view_tip")),
        );
        let st = State::of(&resp, on);
        with_brush(ui.painter(), |b| {
            let inner = seg.shrink(1.5 * k);
            if on {
                b.rrect(
                    inner,
                    (h * 0.5 - 1.5) * k,
                    Fill::Solid(mix(p.gl, p.cy, 0.28)),
                );
                b.rrect_stroke(inner, (h * 0.5 - 1.5) * k, 1.2 * k, p.cy);
            } else if st.hovered {
                b.rrect(
                    inner,
                    (h * 0.5 - 1.5) * k,
                    Fill::Solid(mix(p.gl, p.cy, 0.12)),
                );
            }
            let wd = sans(11.5, if on { p.gl_ink } else { p.gl_dim }, on);
            put(
                b,
                s,
                m,
                wd,
                (sx + (i as f32 + 0.5) * cw, GY0 + 8.0 + h * 0.5 + 4.0),
                cw - 6.0,
                Align2::CENTER_CENTER,
                word,
            );
            if st.focused {
                focus_ring(b, seg, h * 0.5 * k, s);
            }
        });
        if resp.clicked() && !on {
            picked = Some(i);
        }
        face.hits.note(format!("view.{i}"), seg);
        if on {
            face.hits.read("view", word.clone());
        }
    }
    picked
}

/// How many lines draw a table of `n` frames: each frame when there are 12 to 33, else 25
/// (interpolated or sampled), so it reads as a landscape.
fn lines_for(n: usize) -> usize {
    if (12..=33).contains(&n) {
        n
    } else {
        25
    }
}

/// Whether a warp of oscillator `o` bends its cycle.
fn warped(w: &[WarpSlot; 2]) -> bool {
    w.iter().any(|s| s.active())
}

/// The table in perspective (the board's `table`): every frame a line filled with the glass
/// under it, the nearer ones brighter; the frame set in cyan and the one sounding in
/// magenta over them; that one pulled out in front, after its warps (dashed: before).
#[allow(clippy::too_many_arguments)]
fn table3d(
    b: &mut Brush,
    cx: &Cx<'_>,
    table: &Table,
    pos: f32,
    now: Option<f32>,
    w: &[WarpSlot; 2],
    caption: &str,
) {
    let (m, p) = (&cx.m, &cx.p);
    let k = m.k;
    let n = table.frames().max(1);
    let lines = lines_for(n);
    let depth = |q: f32| q * 24.0;
    let none = [WarpSlot::default(); 2];
    let us: Vec<f32> = (0..POINTS)
        .map(|i| i as f32 / (POINTS - 1) as f32)
        .collect();
    let frame_line = |q: f32| -> Vec<Pos2> {
        let (c, _) = cycle(table, q, &none, None);
        let d = depth(q);
        c.iter()
            .zip(&us)
            .map(|(v, u)| {
                let (x, y) = place(d, *u, *v);
                m.p(x, y)
            })
            .collect()
    };
    for j in (0..lines).rev() {
        let q = if lines > 1 {
            j as f32 / (lines - 1) as f32
        } else {
            0.0
        };
        let pts = frame_line(q);
        let tt = 1.0 - q;
        let d = depth(q);
        let base = m.p(0.0, TY - d * DY + AMP * 0.98).y;
        b.area(&pts, base, with_alpha(p.gl, 0.80));
        let ink = mix(mix(p.gl, p.cy, 0.46), p.cy, tt * 0.36);
        b.polyline(&pts, (1.0 + 0.35 * tt) * k, ink);
    }
    let front = now.unwrap_or(pos);
    let marks: Vec<(f32, Color32, f32)> = match now {
        Some(l) => vec![(pos, p.cy, 0.10), (l, p.mg, 0.20)],
        None => vec![(pos, p.cy, 0.16)],
    };
    for (q, col, a) in marks {
        let pts = frame_line(q);
        let axis = m.p(0.0, TY - depth(q) * DY).y;
        b.area(&pts, axis, with_alpha(col, a));
        b.polyline(&pts, 2.6 * k, col);
    }
    let ink = if now.is_some() { p.mg } else { p.cy };
    // Pulled out to the front: guides from the frame's ends to the pane's corners.
    for (u, xx) in [(0.0, PX0), (1.0, PX1)] {
        let (ax, ay) = place(depth(front), u, 0.0);
        b.dashed(
            &[m.p(ax, ay), m.p(xx, PYC - PA - 6.0)],
            k,
            with_alpha(ink, 0.55),
            2.0 * k,
            4.0 * k,
        );
    }
    let (raw, pk) = cycle(table, front, &none, None);
    let (after, _) = cycle(table, front, w, Some(pk));
    let peak = after.iter().fold(1.0f32, |a, v| a.max(v.abs()));
    let pts: Vec<(f32, f32)> = after.iter().zip(&us).map(|(v, u)| (*u, v / peak)).collect();
    let before: Vec<(f32, f32)> = raw.iter().zip(&us).map(|(v, u)| (*u, v / peak)).collect();
    pane(
        b,
        cx,
        &pts,
        warped(w).then_some(&before[..]),
        ink,
        caption,
        false,
    );
}

/// The table laid flat (2D): every frame over one axis, faint, the frame set in cyan and the
/// one sounding in magenta; the cycle pulled out in front as in 3D.
#[allow(clippy::too_many_arguments)]
fn flat2d(
    b: &mut Brush,
    cx: &Cx<'_>,
    table: &Table,
    pos: f32,
    now: Option<f32>,
    w: &[WarpSlot; 2],
    caption: &str,
) {
    let (m, p) = (&cx.m, &cx.p);
    let k = m.k;
    let n = table.frames().max(1);
    let lines = lines_for(n);
    let none = [WarpSlot::default(); 2];
    let (yc, amp) = (176.0, 96.0);
    let us: Vec<f32> = (0..POINTS)
        .map(|i| i as f32 / (POINTS - 1) as f32)
        .collect();
    let at = |c: &[f32]| -> Vec<Pos2> {
        c.iter()
            .zip(&us)
            .map(|(v, u)| m.p(PX0 + u * (PX1 - PX0), yc - v * amp))
            .collect()
    };
    line(b, m, (PX0, yc), (PX1, yc), 1.0, p.gl_grid);
    for j in 0..lines {
        let q = if lines > 1 {
            j as f32 / (lines - 1) as f32
        } else {
            0.0
        };
        let (c, _) = cycle(table, q, &none, None);
        b.polyline(&at(&c), k, mix(p.gl, p.cy, 0.46));
    }
    let marks: Vec<(f32, Color32)> = match now {
        Some(l) => vec![(pos, p.cy), (l, p.mg)],
        None => vec![(pos, p.cy)],
    };
    for (q, col) in marks {
        let (c, _) = cycle(table, q, &none, None);
        b.polyline(&at(&c), 2.6 * k, col);
    }
    let front = now.unwrap_or(pos);
    let ink = if now.is_some() { p.mg } else { p.cy };
    let (raw, pk) = cycle(table, front, &none, None);
    let (after, _) = cycle(table, front, w, Some(pk));
    let peak = after.iter().fold(1.0f32, |a, v| a.max(v.abs()));
    let pts: Vec<(f32, f32)> = after.iter().zip(&us).map(|(v, u)| (*u, v / peak)).collect();
    let before: Vec<(f32, f32)> = raw.iter().zip(&us).map(|(v, u)| (*u, v / peak)).collect();
    pane(
        b,
        cx,
        &pts,
        warped(w).then_some(&before[..]),
        ink,
        caption,
        false,
    );
}

/// Partes (the board's `partes`): the partials where they sound on an axis of octaves, each
/// with the whole harmonic it left behind; in front, the first four periods. Returns each
/// partial drawn (ratio, dB).
fn partes(b: &mut Brush, cx: &Cx<'_>, parts: &[(f32, f32)], caption: &str) -> Vec<(f32, f32)> {
    let (s, m, p) = (cx.s, &cx.m, &cx.p);
    let k = m.k;
    let (x0, x1, y0, y1) = (280.0, 1000.0, GY0 + 44.0, 264.0);
    let top = parts.last().map_or(2.0, |q| q.0).max(2.0);
    let xr = |r: f32| x0 + r.max(1.0).ln() / top.ln() * (x1 - x0);
    let yd = |d: f32| y0 - d.max(-60.0) / 60.0 * (y1 - y0);
    for d in [0.0f32, -30.0, -60.0] {
        line(b, m, (x0 - 10.0, yd(d)), (x1 + 6.0, yd(d)), 1.0, p.gl_grid);
        let word = if d == 0.0 {
            "0 dB".to_string()
        } else {
            format!("\u{2212}{:.0}", -d)
        };
        put(
            b,
            s,
            m,
            sans(11.0, p.gl_dim, false),
            (x0 - 16.0, yd(d) + 4.0),
            40.0,
            Align2::RIGHT_CENTER,
            &super::nb(&word),
        );
    }
    let mut out = Vec::with_capacity(parts.len());
    let gap = if parts.len() > 1 {
        (xr(parts[parts.len() - 1].0) - xr(parts[parts.len() - 2].0)).abs()
    } else {
        10.0
    };
    let bw = (gap * 0.6).clamp(1.0, 3.0);
    for (i, (ra, a)) in parts.iter().enumerate() {
        let h = (i + 1) as f32;
        let db = 20.0 * a.max(1e-6).log10();
        out.push((*ra, db));
        let foot = if i == 0 { y1 } else { y1 - 22.0 };
        let y = yd(db).min(foot - 2.0);
        line(b, m, (xr(h), y1), (xr(h), y1 - 12.0), 1.2, p.gl_dim);
        if i > 0 {
            line(
                b,
                m,
                (xr(h), y1 - 12.0),
                (xr(*ra), y1 - 22.0),
                0.8,
                with_alpha(p.gl_dim, 0.6),
            );
        }
        line(b, m, (xr(*ra), y), (xr(*ra), foot), bw, p.cy);
        b.circle(m.p(xr(*ra), y), (bw + 1.0).min(4.0) * k, Fill::Solid(p.cy));
    }
    let mut last = f32::MIN;
    for h in [
        1usize, 2, 3, 4, 6, 8, 12, 16, 24, 32, 48, 64, 96, 128, 192, 256,
    ] {
        if h > parts.len() {
            break;
        }
        let x = xr(h as f32);
        if x - last < 22.0 {
            continue;
        }
        last = x;
        put(
            b,
            s,
            m,
            mono(11.0, p.gl_dim),
            (x, y1 + 14.0),
            30.0,
            Align2::CENTER_CENTER,
            &h.to_string(),
        );
    }
    let pts: Vec<(f32, f32)> = (0..=960)
        .map(|i| {
            let tt = 4.0 * i as f32 / 960.0;
            let v: f32 = parts
                .iter()
                .map(|(r, a)| a * (std::f32::consts::TAU * r * tt).sin())
                .sum();
            (i as f32 / 960.0, v)
        })
        .collect();
    let peak = pts.iter().fold(1e-6f32, |m, q| m.max(q.1.abs()));
    let pts: Vec<(f32, f32)> = pts.iter().map(|(x, v)| (*x, v / peak)).collect();
    pane(b, cx, &pts, None, p.mg, caption, false);
    out
}

/// The seconds the grain cloud spans.
const SPAN: f32 = 3.0;

/// The position of oscillator `o` over time, as its LFOs carry it from a note's start: the
/// knob plus each LFO routed to it (its wave at its rate and phase), clamped to the table.
fn pos_path(spec: &NativeSpec, o: usize) -> (Vec<(f32, f32)>, Option<String>) {
    use cantus_core::inst::modulation::connections;
    use cantus_dsp::unda::modsrc::{wave, LfoWave, Shape};
    let pos = spec.get(&key(o, "pos"));
    let pkey = key(o, "pos");
    let lfos: Vec<(usize, f32)> = connections(spec)
        .filter(|c| c.on && c.dst == pkey && c.src.starts_with("lfo"))
        .filter_map(|c| c.src[3..].parse::<usize>().ok().map(|l| (l, c.amount)))
        .collect();
    let first = lfos
        .first()
        .map(|(l, _)| crate::views::inst::frame::source_label(&format!("lfo{l}")));
    let shape = Shape::default();
    let path = (0..=80)
        .map(|i| {
            let tt = SPAN * i as f32 / 80.0;
            let v = lfos.iter().fold(pos, |acc, (l, amt)| {
                let g = |f: &str| spec.get(&format!("lfo{l}.{f}"));
                let w = LfoWave::from_index(g("wave"));
                let w = if matches!(w, LfoWave::SampleHold | LfoWave::SmoothRandom) {
                    LfoWave::Sine
                } else {
                    w
                };
                let x = (g("phase") / 360.0 + g("rate") * tt).rem_euclid(1.0);
                acc + amt * wave(w, x, 0.0, 0.0, &shape)
            });
            (tt, v.clamp(0.0, 1.0))
        })
        .collect();
    (path, first)
}

/// The grains of the first `SPAN` seconds of a note by the engine's own scheduler
/// (`unda_grana`: its hash, its jitter, its spray): each one's start and frame.
fn grains(spec: &NativeSpec, o: usize, frames: usize, path: &[(f32, f32)]) -> Vec<(f32, usize)> {
    use cantus_dsp::unda::modsrc::unit;
    let g = |f: &str| spec.get(&key(o, f));
    let (density, spray) = (g("density").max(0.1), g("spray"));
    let seed = 1u64;
    let at = |tt: f32| {
        let i = ((tt / SPAN) * 80.0).clamp(0.0, 80.0);
        let (a, z) = (i.floor() as usize, (i.ceil() as usize).min(80));
        let f = i - a as f32;
        path[a].1 + (path[z].1 - path[a].1) * f
    };
    let mut out = Vec::new();
    let (mut tt, mut n) = (0.0f32, 0u64);
    while tt < SPAN && out.len() < 4000 {
        let sp = spray * 10.0 * (2.0 * unit(&[seed, 0x6A, n, 4]) - 1.0);
        let fp =
            ((at(tt) + sp) * (frames.max(1) - 1) as f32).clamp(0.0, (frames.max(1) - 1) as f32);
        out.push((tt, fp.round() as usize));
        n += 1;
        tt += (0.75 + 0.5 * unit(&[seed, 0x7B, n])) / density;
    }
    out
}

/// Grana (the board's `grana`): time across, the table's frames up; each grain as long as it
/// sounds and shaped by its window, within the spray's reach of the position; in front, how
/// much they add up to. Returns how many grains it drew.
#[allow(clippy::too_many_arguments)]
fn grana(
    b: &mut Brush,
    cx: &Cx<'_>,
    spec: &NativeSpec,
    o: usize,
    frames: usize,
    caption: &str,
) -> usize {
    let (s, m, p) = (cx.s, &cx.m, &cx.p);
    let (x0, x1, y0, y1) = (296.0, 1000.0, GY0 + 46.0, 262.0);
    let top = (frames.max(2) - 1) as f32;
    let xt = |tt: f32| x0 + tt / SPAN * (x1 - x0);
    let yf = |f: f32| y1 - f / top * (y1 - y0);
    let rows = [0.0, (0.3 * top).round(), (0.6 * top).round(), top];
    for (i, f) in rows.iter().enumerate() {
        line(b, m, (x0, yf(*f)), (x1, yf(*f)), 1.0, p.gl_grid);
        let word = if i == 3 {
            tf("face.unda.frame_n", &[("k", &format!("{:.0}", f + 1.0))])
        } else {
            format!("{:.0}", f + 1.0)
        };
        put(
            b,
            s,
            m,
            sans(11.0, p.gl_dim, false),
            (x0 - 8.0, yf(*f) + 4.0),
            70.0,
            Align2::RIGHT_CENTER,
            &super::nb(&word),
        );
    }
    for sec in 0..=3 {
        let x = xt(sec as f32);
        line(b, m, (x, y0), (x, y1), 1.0, p.gl_grid);
        put(
            b,
            s,
            m,
            mono(11.0, p.gl_dim),
            (x, y1 + 15.0),
            30.0,
            Align2::CENTER_CENTER,
            &format!("{sec}\u{a0}s"),
        );
    }
    let (path, lfo) = pos_path(spec, o);
    let reach = spec.get(&key(o, "spray")) * 10.0;
    let hi: Vec<Pos2> = path
        .iter()
        .map(|(tt, q)| m.p(xt(*tt), yf((q + reach).clamp(0.0, 1.0) * top)))
        .collect();
    let lo: Vec<Pos2> = path
        .iter()
        .map(|(tt, q)| m.p(xt(*tt), yf((q - reach).clamp(0.0, 1.0) * top)))
        .collect();
    b.between_soft(&hi, &lo, with_alpha(p.cy, 0.12));
    let pos = spec.get(&key(o, "pos")).clamp(0.0, 1.0);
    line(b, m, (x0, yf(pos * top)), (x1, yf(pos * top)), 1.8, p.cy);
    let list = grains(spec, o, frames, &path);
    let glen = spec.get(&key(o, "glen")).max(0.001);
    let half = 5.5f32.min((y1 - y0) / top * 0.5 + 2.0).max(2.5);
    for (t0, f) in &list {
        let y = yf(*f as f32);
        // Its window above and below its frame: a Hann lens, pointed at both ends (not
        // convex, so filled as the band between its two edges, feathered as the kit's
        // fills; its first and last points, of no height, left out so the feather draws no
        // whisker past the tips).
        let mid = m.p(0.0, y).y;
        let up: Vec<Pos2> = (1..14)
            .map(|i| {
                let tt = (t0 + glen * i as f32 / 14.0).min(SPAN);
                let hh = half * (0.5 - 0.5 * (std::f32::consts::TAU * i as f32 / 14.0).cos());
                m.p(xt(tt), y - hh)
            })
            .collect();
        let down: Vec<Pos2> = up.iter().map(|q| Pos2::new(q.x, 2.0 * mid - q.y)).collect();
        b.between_soft(&up, &down, with_alpha(p.mg, 0.80));
    }
    if let Some(src) = lfo {
        // Which way it carries the position first.
        let up = path.len() < 2 || path[1].1 >= path[0].1;
        let key = if up {
            "face.unda.carries_up"
        } else {
            "face.unda.carries_down"
        };
        let word = tf(key, &[("src", &src)]);
        put(
            b,
            s,
            m,
            sans(11.0, p.gl_dim, false),
            (x0 + 6.0, y0 + 10.0),
            300.0,
            Align2::LEFT_CENTER,
            &word,
        );
    }
    // How much they add up to: the windows summed over the three seconds.
    let sum: Vec<f32> = (0..=480)
        .map(|i| {
            let tt = SPAN * i as f32 / 480.0;
            list.iter()
                .filter(|(g0, _)| tt >= *g0 && tt - g0 <= glen)
                .map(|(g0, _)| 0.5 - 0.5 * (std::f32::consts::TAU * (tt - g0) / glen).cos())
                .sum()
        })
        .collect();
    let peak = sum.iter().fold(1e-6f32, |a, v| a.max(*v));
    let pts: Vec<(f32, f32)> = sum
        .iter()
        .enumerate()
        .map(|(i, v)| (i as f32 / 480.0, v / peak))
        .collect();
    pane(b, cx, &pts, None, p.mg, caption, true);
    list.len()
}

/// A count as the caption says it: a word when it is near one to nine, else whole, else one
/// decimal.
fn about(v: f32) -> String {
    let n = v.round();
    if (v - n).abs() >= 0.05 {
        format!("{v:.1}")
    } else if (1.0..=9.0).contains(&n) {
        t(&format!("face.unda.count_{n:.0}"))
    } else {
        format!("{n:.0}")
    }
}

/// The glass of oscillator `o`: its bar, then its engine's picture or its table, as its
/// switch chooses; the table and the grains scrub the position (drag up and down, one undo
/// step).
pub(super) fn picture(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    cx: &Cx<'_>,
    face: &mut Face,
    spec: &NativeSpec,
    o: usize,
) {
    let (s, m, p) = (cx.s, &cx.m, &cx.p);
    let engine = super::super::engines::engine(spec, o);
    let frames = frames_of(app, spec, o);
    let pos = spec.get(&key(o, "pos")).clamp(0.0, 1.0);
    let flat = app.inst.wavetable.flat[o];
    let shown = match engine {
        1 if !face.table[o] => Picture::Partials,
        2 if !face.table[o] => Picture::Grains,
        0 if flat => Picture::Flat,
        _ => Picture::Table,
    };
    // The frame the newest voice plays: magenta wherever it is.
    let now = cx
        .sounding
        .then(|| cx.tele[cantus_engine::inst::wavetable::tel::POS + o].clamp(0.0, 1.0));
    let set_word = tf(
        "face.unda.set_frame",
        &[("k", &(frame_of(pos, frames) + 1).to_string())],
    );
    let w = super::super::osc_view::warps(spec, o);
    let (legend, views, chosen): (Vec<(Color32, String)>, [&str; 2], usize) = match shown {
        Picture::Partials => {
            let n = spec.get(&key(o, "partials")).round() as usize;
            (
                vec![
                    (p.cy, tf("face.unda.the_partials", &[("n", &n.to_string())])),
                    (p.gl_dim, t("face.unda.harmonic_would_be")),
                ],
                ["face.unda.partials", "face.unda.table"],
                0,
            )
        }
        Picture::Grains => (
            vec![
                (
                    p.cy,
                    tf(
                        "face.unda.set_reach",
                        &[("k", &(frame_of(pos, frames) + 1).to_string())],
                    ),
                ),
                (p.mg, t("face.unda.the_grains")),
            ],
            ["face.unda.grains", "face.unda.table"],
            0,
        ),
        _ => {
            let mut l = vec![(p.cy, set_word)];
            if let Some(q) = now {
                l.push((
                    p.mg,
                    tf(
                        "face.unda.sounding_frame",
                        &[("k", &(frame_of(q, frames) + 1).to_string())],
                    ),
                ));
            }
            let views = match engine {
                1 => ["face.unda.partials", "face.unda.table"],
                2 => ["face.unda.grains", "face.unda.table"],
                _ => ["unda.view_3d", "unda.view_2d"],
            };
            let chosen = match engine {
                0 => flat as usize,
                _ => 1,
            };
            (l, views, chosen)
        }
    };
    if let Some(i) = bar(app, ui, cx, face, spec, o, &legend, (views, chosen)) {
        if engine == 0 {
            app.inst.wavetable.flat[o] = i == 1;
        } else {
            face.table[o] = i == 1;
        }
    }
    face.hits.picture = shown;
    let table = super::super::osc_view::table_for(&mut app.inst.wavetable, spec, o);
    let Some(table) = table else {
        with_brush(ui.painter(), |b| {
            let wd = sans(12.0, p.mg, true);
            put(
                b,
                s,
                m,
                wd,
                ((GX0 + GX1) * 0.5, 210.0),
                GX1 - GX0 - 40.0,
                Align2::CENTER_CENTER,
                &t("unda.table_missing"),
            );
        });
        return;
    };
    let caption = match shown {
        Picture::Partials => {
            if spec.get(&key(o, "stretch")).abs() > 1e-4 {
                t("face.unda.periods_stretched")
            } else {
                t("face.unda.periods_whole")
            }
        }
        Picture::Grains => {
            let at_once = spec.get(&key(o, "density")) * spec.get(&key(o, "glen"));
            tf("face.unda.grains_sum", &[("n", &about(at_once))])
        }
        _ => {
            let base = t("face.unda.after_warps");
            match (0..2).find(|&k| w[k].active()) {
                Some(k) => {
                    let mode = spec.get(&key(o, &format!("warp{}", k + 1)));
                    let name = cantus_core::inst::wavetable::WARPS
                        .get(mode.round().max(0.0) as usize)
                        .map(|n| t(&format!("unda.warp.{n}")))
                        .unwrap_or_default();
                    tf(
                        "face.unda.after_warp",
                        &[
                            ("cap", &base),
                            ("warp", &name),
                            ("amt", &format!("{:.0}", w[k].amt * 100.0)),
                        ],
                    )
                }
                None => base,
            }
        }
    };
    let caption = super::minus(&caption);
    face.hits.read("caption", caption.replace('\u{a0}', " "));
    let shown_now = match shown {
        Picture::Table | Picture::Flat => now,
        _ => None,
    };
    face.hits.sounding = shown_now.map(|q| frame_of(q, frames));
    with_brush(ui.painter(), |b| match shown {
        Picture::Table => table3d(b, cx, &table, pos, shown_now, &w, &caption),
        Picture::Flat => flat2d(b, cx, &table, pos, shown_now, &w, &caption),
        Picture::Partials => {
            let parts = partials(&table, spec, o);
            face.hits.partials = partes(b, cx, &parts, &caption);
        }
        Picture::Grains => face.hits.grains = grana(b, cx, spec, o, frames, &caption),
        Picture::None => {}
    });
    // Scrub the position on the table and the grains (not on the bar, nor on the pane).
    if matches!(shown, Picture::Table | Picture::Flat | Picture::Grains) {
        let area = m.r(
            GX0 + 4.0,
            GY0 + 32.0,
            GX1 - GX0 - 8.0,
            PYC - PA - 10.0 - (GY0 + 32.0),
        );
        let pkey = key(o, "pos");
        let resp = ui.interact(
            area,
            egui::Id::new(("unda-front-scrub", cx.track.0, o)),
            Sense::click_and_drag(),
        );
        if resp.dragged() {
            let fine = if ui.input(|i| i.modifiers.shift) {
                0.2
            } else {
                1.0
            };
            let v = (pos - fine * resp.drag_delta().y / area.height().max(1.0)).clamp(0.0, 1.0);
            app.set_inst_value(cx.track, &pkey, v, true);
        }
        if resp.drag_stopped() {
            app.end_gesture();
        }
        if resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeVertical);
        }
        let shown_pos = super::super::osc_view::frame_text(pos, frames);
        super::super::parts::display_hint(ui, &resp, "face.unda.table_tip", &shown_pos);
        face.hits.note("scrub", area);
    }
    let _ = live_pos;
}
