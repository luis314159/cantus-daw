//! The ceiling's glass and the meters beside it (Terminus's face, `limiter_ceiling.rs`; the
//! board `docs/round51/faces5/terminus-A.png`).
//!
//! One dark glass in two regions with one scale each. Above, on a dB scale that keeps the
//! ceiling 8.5 dB under its top (the horizon of the picture, whatever the ceiling): the
//! output under the red line and, over it hatched red, what the limiter takes — the input
//! after the gain and the clipper, over the ceiling — with what the clipper took first in
//! amber at each peak's top. Below, on its own LUFS scale round the target: the short-term
//! loudness along the song, the target dotted. The selection is shaded through both; under
//! them each bar's deepest reduction is printed (a click on it moves the playhead there).
//! Everything is the telemetry's columns as the editor keeps them (`State::live`, in song
//! time `State::song`).

use super::super::board::Map;
use super::super::frame;
use super::super::host::FxHost;
use super::ceiling::{act_ui, bloom, mono, put, sans, seg_ui, sounds, text_w, Grab};
use super::{fill_strips, live_step, SongCtx, State, View, BUCKET, SPANS};
use crate::kit::color::{mix, with_alpha};
use crate::kit::hint::{self, Caps};
use crate::kit::skin::boards::TerminusInk;
use crate::kit::skin::Weight;
use crate::kit::text::Src;
use crate::kit::{with_brush, Brush, Fill, Style};
use cantus_core::{Ticks, PPQ};
use cantus_dsp::terminus::{LimSettings, Monitor, T_MATCH};
use egui::{pos2, Align2, Pos2, Rect, Sense};

/// The glass (board).
const GX: f32 = 146.0;
const GY: f32 = 44.0;
const GW: f32 = 582.0;
const GH: f32 = 250.0;
/// The plot: the music above (dB), the loudness lane below (LUFS).
const PX0: f32 = GX + 66.0;
const PX1: f32 = GX + GW - 38.0;
const PY0: f32 = GY + 38.0;
const PY1: f32 = GY + GH - 90.0;
const LY0: f32 = PY1 + 9.0;
const LY1: f32 = GY + GH - 38.0;
/// The music's scale round the ceiling: this much over it, this much under.
const OVER: f32 = 8.5;
const UNDER: f32 = 12.5;
/// The loudness lane round the target: this much over it, this much under.
const L_OVER: f32 = 6.0;
const L_UNDER: f32 = 2.0;

/// The board y of a level `db` on the music's scale, the ceiling at `ceil`.
pub fn dy(db: f32, ceil: f32) -> f32 {
    let top = ceil + OVER;
    let d = db.clamp(ceil - UNDER, top);
    PY0 + (PY1 - PY0) * (top - d) / (OVER + UNDER)
}

/// The board y of a loudness on the lane's scale, the target at `target`.
pub fn ldy(lufs: f32, target: f32) -> f32 {
    let top = target + L_OVER;
    let d = lufs.clamp(target - L_UNDER, top);
    LY0 + (LY1 - LY0) * (top - d) / (L_OVER + L_UNDER)
}

/// The glass: its head, the music and the loudness, the bars' cuts; its gestures.
#[allow(clippy::too_many_arguments)]
pub(super) fn glass(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &TerminusInk,
    ls: &LimSettings,
    song: &SongCtx,
    tel: &[f32; 64],
) {
    let k = m.k;
    let ceil = ls.ceiling_db;
    let target = host.spec().get("target");
    let music = m.r(PX0, PY0, PX1 - PX0, PY1 - PY0);
    let full = m.r(GX, GY, GW, GH);
    let area = m.r(PX0, PY0 - 4.0, PX1 + 24.0 - PX0, LY1 - PY0 + 4.0);
    let resp = ui.interact(
        area,
        ui.id().with("terminus-glass"),
        Sense::click_and_drag(),
    );
    let hover = resp.hover_pos();
    let ys = |db: f32| m.p(0.0, dy(db, ceil)).y;
    let yl = |l: f32| m.p(0.0, ldy(l, target)).y;
    let (cy, ty) = (ys(ceil), yl(target));
    let grip = m.r(PX1 + 12.0, dy(ceil, ceil) - 7.0, 10.0, 14.0);
    let lane = m.r(PX0, LY0, PX1 - PX0, LY1 - LY0);
    let held = st.face.drag;
    let near_c = |h: Pos2| {
        grip.expand(3.0 * k).contains(h) || (music.contains(h) && (h.y - cy).abs() < 6.0 * k)
    };
    let near_t = |h: Pos2| lane.contains(h) && (h.y - ty).abs() < 5.0 * k;
    let ceiling_hot = held == Some(Grab::Ceiling) || (held.is_none() && hover.is_some_and(near_c));
    let target_hot =
        held == Some(Grab::Target) || (held.is_none() && !ceiling_hot && hover.is_some_and(near_t));

    // The pixel runs: the live picture held where the sound stopped (ADR 0192).
    let mut strips = std::mem::take(&mut st.strips);
    let saved = st.frozen_at;
    if st.view == View::Live && saved.is_none() {
        st.frozen_at = st.face.now.end;
    }
    fill_strips(st, music, &mut strips);
    st.frozen_at = saved;
    let mut pts = std::mem::take(&mut st.pts);
    let mut tops = std::mem::take(&mut st.face.tops);
    tops.clear();

    let view = st.view;
    let (song_start, song_len) = (st.song_start, st.song_len.max(1.0));
    let x_of = |t: f64| music.left() + ((t - song_start) / song_len) as f32 * music.width();
    // The bar lines in view (song) and the cuts' groups.
    let mut bars = std::mem::take(&mut st.face.bars);
    bars.clear();
    if view == View::Song {
        song.bar_lines(song_start, song_start + song_len, |bar, at| {
            bars.push((bar, at))
        });
    }

    // The hovered run and its words.
    let hovered = hover
        .filter(|h| music.contains(*h) && held.is_none() && !ceiling_hot)
        .and_then(|h| {
            strips
                .iter()
                .find(|sp| h.x >= sp.x0 && h.x < sp.x1.max(sp.x0 + 1.0))
                .map(|sp| (h, *sp))
        });
    if let Some((h, sp)) = hovered {
        let lang = crate::i18n::locale();
        let key = (sp.x0.to_bits(), sp.x1.to_bits(), lang);
        if st.words.hover != Some(key) {
            let when = match sp.col.tick {
                Some(tick) => {
                    let (bar, beat) = song.bar_beat(tick);
                    format!("{bar}.{beat}")
                }
                None => format!(
                    "\u{2212}{:.2} s",
                    (music.right() - h.x) / music.width() * st.span_s
                ),
            };
            let c = sp.col;
            st.words.hover_text = crate::i18n::tf(
                "lim.hover",
                &[
                    ("when", &when),
                    ("inp", &super::fmt_db(c.input_db)),
                    ("out", &super::fmt_db(c.output_db)),
                    ("gr", &format!("{:.1}", c.gr_db)),
                    ("s", &super::fmt_lufs(c.short_term as f64)),
                ],
            );
            st.words.hover = Some(key);
        }
    }

    let glow = bloom(p);
    let heard = strips.iter().any(|sp| sounds(&sp.col));
    with_brush(&ui.painter_at(full), |b| {
        // The selection, through both regions.
        let sel = if view == View::Song { song.sel } else { None };
        let sel_x = sel.map(|(a, bb)| {
            (
                x_of(a as f64).max(music.left()),
                x_of(bb as f64).min(music.right()),
            )
        });
        if let Some((x0, x1)) = sel_x.filter(|(a, bb)| bb > a) {
            b.rect(
                Rect::from_x_y_ranges(x0..=x1, music.top()..=lane.bottom()),
                Fill::Solid(with_alpha(p.sel, 0.17)),
            );
        }
        // The dB lines and their numbers; the rule between the regions.
        let low = ((ceil - UNDER + 0.5) / 6.0).ceil() * 6.0;
        let mut db = low;
        while db <= ceil + OVER - 0.5 {
            b.hline(music.left(), music.right(), b.snap_mid(ys(db)), k, p.grid);
            super::with_fmt(format_args!("{}", Whole(db)), |t| {
                let at = (PX0 - 7.0, dy(db, ceil) + 4.0);
                put(
                    b,
                    s,
                    m,
                    &mono(11.0, p.g_dim),
                    at,
                    egui::Align::Max,
                    Src::Str(t),
                );
            });
            db += 6.0;
        }
        let words = sans(11.0, p.g_dim, Weight::Regular);
        put(
            b,
            s,
            m,
            &words,
            (GX + 10.0, dy(low, ceil) + 4.0),
            egui::Align::Min,
            Src::Str("dB"),
        );
        b.hline(
            m.p(GX + 6.0, 0.0).x,
            m.p(GX + GW - 6.0, 0.0).x,
            m.p(0.0, PY1 + 4.5).y,
            k,
            mix(p.grid, p.white, 0.18),
        );
        // Time: the bars (song) or the seconds (live).
        if view == View::Song {
            for &(_, at) in &bars {
                let x = x_of(at);
                if x > music.left() + 0.5 && x < music.right() - 0.5 {
                    b.vline(b.snap_mid(x), music.top(), lane.bottom(), k, p.grid);
                }
            }
        } else {
            let step = live_step(st.span_s);
            let mut sec = step;
            while sec < st.span_s - 1e-3 {
                let x = music.right() - sec / st.span_s * music.width();
                b.vline(b.snap_mid(x), music.top(), lane.bottom(), k, p.grid);
                sec += step;
            }
        }

        // The output under the ceiling: from the line, a fill that fades to the foot.
        for sp in &strips {
            let (x0, x1) = (sp.x0.max(music.left()), sp.x1.min(music.right()));
            if x1 <= x0 || sp.col.output_db < ceil - UNDER - 1.0 {
                continue;
            }
            let y = ys(sp.col.output_db.min(ceil));
            let t = ((y - cy) / (music.bottom() - cy).max(1.0)).clamp(0.0, 1.0);
            let top = with_alpha(p.wave, 0.75 + (0.18 - 0.75) * t);
            b.rect(
                Rect::from_min_max(pos2(x0, y), pos2(x1, music.bottom())),
                Fill::V(top, with_alpha(p.wave, 0.18)),
            );
        }
        // What the limiter takes (over the ceiling, hatched) and what the clipper took first
        // (amber, at the peak's top).
        for sp in &strips {
            let (x0, x1) = (sp.x0.max(music.left()), sp.x1.min(music.right()));
            if x1 <= x0 {
                continue;
            }
            let c = &sp.col;
            let top = c.input_db - c.clip_db;
            if top > ceil + 0.05 {
                let y = ys(top);
                tops.push((x0, x1, y));
                b.rect(
                    Rect::from_min_max(pos2(x0, y), pos2(x1, cy)),
                    Fill::Solid(with_alpha(p.red, 0.18)),
                );
            }
            if c.clip_db > 0.05 && c.input_db > ceil - UNDER {
                b.rect(
                    Rect::from_min_max(pos2(x0, ys(c.input_db)), pos2(x1, ys(top))),
                    Fill::Solid(p.amber),
                );
            }
        }
        hatch(b, &tops, cy, 5.0 * k, 1.2 * k, with_alpha(p.red, 0.9));
        // The cut's edge, a line along each run of tops.
        pts.clear();
        let mut last = f32::NEG_INFINITY;
        for &(x0, x1, y) in &tops {
            if x0 > last + 1.5 {
                edge(b, &pts, p, glow, k);
                pts.clear();
            }
            pts.push(pos2(x0, y));
            pts.push(pos2(x1, y));
            last = x1;
        }
        edge(b, &pts, p, glow, k);

        // The short-term loudness along the time, broken where the song has a gap.
        pts.clear();
        let mut last = f32::NEG_INFINITY;
        for sp in &strips {
            let (x0, x1) = (sp.x0.max(music.left()), sp.x1.min(music.right()));
            if x1 <= x0 {
                continue;
            }
            let v = sp.col.short_term;
            let gap = sp.x0 > last + 1.5;
            last = sp.x1;
            if gap || !v.is_finite() || v < -70.0 {
                loud_line(b, &pts, p, glow, k);
                pts.clear();
            }
            if v.is_finite() && v >= -70.0 {
                pts.push(pos2((x0 + x1) * 0.5, yl(v)));
            }
        }
        loud_line(b, &pts, p, glow, k);
        if let Some((x0, x1)) = sel_x.filter(|(a, bb)| bb > a) {
            for x in [x0, x1] {
                b.vline(x, music.top(), lane.bottom(), k, with_alpha(p.sel, 0.8));
            }
        }

        // The target, dotted on the lane's own scale, and the lane's words.
        b.dashed(
            &[pos2(music.left(), ty), pos2(music.right(), ty)],
            if target_hot { 2.2 } else { 1.4 } * k,
            p.loud,
            2.0 * k,
            4.0 * k,
        );
        let (tb, ub) = (ldy(target, target) + 4.0, ldy(target + 4.0, target) + 4.0);
        super::with_fmt(format_args!("{}", Whole(target)), |t| {
            put(
                b,
                s,
                m,
                &mono(11.0, p.loud),
                (PX1 + 6.0, tb),
                egui::Align::Min,
                Src::Str(t),
            );
        });
        super::with_fmt(format_args!("{}", Whole(target + 4.0)), |t| {
            put(
                b,
                s,
                m,
                &mono(11.0, p.g_dim),
                (PX1 + 6.0, ub),
                egui::Align::Min,
                Src::Str(t),
            );
        });
        sans(11.0, p.g_dim, Weight::Regular).put(
            b,
            s,
            m,
            (GX + 10.0, ub),
            56.0,
            Align2::LEFT_CENTER,
            Src::Key("face.terminus.loudness"),
        );
        sans(11.0, p.loud, Weight::SemiBold).put(
            b,
            s,
            m,
            (GX + 10.0, tb),
            56.0,
            Align2::LEFT_CENTER,
            Src::Key("face.terminus.target"),
        );

        // The ceiling: the horizon, on to the glass's edge, and its grip.
        let (a, z) = (pos2(music.left(), cy), pos2(full.right(), cy));
        let w = if ceiling_hot { 3.0 } else { 2.2 } * k;
        if glow > 0.0 {
            b.glow_polyline(
                &[a, z],
                w,
                p.red,
                with_alpha(p.red, 0.25 * glow),
                1.9 * k * glow,
            );
        } else {
            b.segment(a, z, w, p.red, false);
        }
        b.rrect(grip, 3.0 * k, Fill::V(p.grip0, p.grip1));
        b.rrect_stroke(grip, 3.0 * k, 0.8 * k, p.grip_edge);
        for j in 0..3 {
            let y = grip.top() + (3.0 + 4.0 * j as f32) * k;
            b.hline(
                grip.left() + 2.5 * k,
                grip.right() - 2.5 * k,
                y,
                0.8 * k,
                p.grip_line,
            );
        }
        // Now: the playhead (song view).
        if view == View::Song {
            let x = x_of(song.playhead);
            if x >= music.left() && x <= music.right() {
                b.vline(
                    x,
                    music.top() - 4.0 * k,
                    lane.bottom(),
                    1.2 * k,
                    with_alpha(p.white, 0.75),
                );
            }
        }
        if let Some((h, _)) = hovered {
            b.vline(
                b.snap_mid(h.x),
                music.top(),
                lane.bottom(),
                k,
                with_alpha(p.g_dim, 0.8),
            );
        }
        if !heard {
            let key = if view == View::Song {
                "lim.empty_song"
            } else {
                "lim.empty_live"
            };
            sans(12.0, p.g_dim, Weight::Regular).put(
                b,
                s,
                m,
                ((PX0 + PX1) * 0.5, (PY0 + PY1) * 0.5),
                PX1 - PX0 - 20.0,
                Align2::CENTER_CENTER,
                Src::Key(key),
            );
        }
    });
    // The connector: the ceiling's line lands in its ring.
    with_brush(ui.painter(), |b| {
        let (a, z) = (m.p(GX + GW, dy(ceil, ceil)), m.p(749.0, dy(ceil, ceil)));
        if glow > 0.0 {
            b.glow_polyline(
                &[a, z],
                2.2 * k,
                p.red,
                with_alpha(p.red, 0.25 * glow),
                1.9 * k * glow,
            );
        } else {
            b.segment(a, z, 2.2 * k, p.red, false);
        }
    });
    st.face.now.strips = strips.len();
    cuts(host, st, ui, s, m, p, song, &strips, &bars, music);
    head(st, ui, s, m, p, ls, tel, hovered.is_some());

    // ---- gestures ----
    let ld = (OVER + UNDER) / (PY1 - PY0);
    let ll = (L_OVER + L_UNDER) / (LY1 - LY0);
    if resp.drag_started() {
        let origin = ui
            .input(|i| i.pointer.press_origin())
            .or(resp.interact_pointer_pos());
        if let Some(h) = origin {
            st.face.drag = if near_c(h) {
                st.face.drag_from = (h.y, ceil);
                Some(Grab::Ceiling)
            } else if near_t(h) {
                st.face.drag_from = (h.y, target);
                Some(Grab::Target)
            } else if st.view == View::Song {
                Some(Grab::Pan)
            } else {
                None
            };
        }
    }
    if resp.dragged() {
        let (y0, v0) = st.face.drag_from;
        match (st.face.drag, resp.interact_pointer_pos()) {
            (Some(Grab::Ceiling), Some(h)) => {
                let v = ((v0 - (h.y - y0) / k * ld) * 10.0).round() / 10.0;
                host.set("ceiling", v.clamp(-30.0, 0.0), Some("ceiling"));
            }
            (Some(Grab::Target), Some(h)) => {
                let v = ((v0 - (h.y - y0) / k * ll) * 10.0).round() / 10.0;
                host.set("target", v.clamp(-36.0, -5.0), Some("target"));
            }
            (Some(Grab::Pan), _) => {
                st.follow = false;
                st.song_start -= resp.drag_delta().x as f64 / music.width() as f64 * st.song_len;
            }
            _ => {}
        }
    }
    if resp.drag_stopped() {
        if matches!(st.face.drag, Some(Grab::Ceiling | Grab::Target)) {
            host.end_gesture();
        }
        st.face.drag = None;
    }
    if resp.double_clicked() {
        match st.view {
            View::Song => st.follow = true,
            View::Live => st.frozen_at = None,
        }
    }
    if resp.hovered() && view == View::Song {
        let (scroll, zoom) = ui.input(|i| (i.smooth_scroll_delta, i.zoom_delta()));
        if zoom != 1.0 {
            let anchor = hover
                .map(|h| {
                    st.song_start + ((h.x - music.left()) / music.width()) as f64 * st.song_len
                })
                .unwrap_or(st.song_start + st.song_len * 0.5);
            let len = (st.song_len / zoom as f64).clamp(PPQ as f64, PPQ as f64 * 4.0 * 512.0);
            st.song_start = anchor - (anchor - st.song_start) * len / st.song_len;
            st.song_len = len;
            st.follow = false;
        } else if scroll.x != 0.0 || scroll.y != 0.0 {
            let d = if scroll.x != 0.0 { scroll.x } else { scroll.y };
            st.song_start -= d as f64 / music.width() as f64 * st.song_len;
            st.follow = false;
        }
    }
    if ceiling_hot || target_hot {
        ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeVertical);
    }
    if resp.hovered() {
        hint::set_text(
            ui.ctx(),
            frame::tr("lim.card.history"),
            frame::tr("face.terminus.glass_tip"),
            Caps::NONE,
        );
    }
    let h = &mut st.face.hits;
    h.plot = Rect::from_min_max(music.min, lane.max);
    h.grip = grip;
    h.target_y = ty;
    st.strips = strips;
    st.pts = pts;
    st.face.tops = tops;
    st.face.bars = bars;
}

/// A scale's number: whole when it is, else one decimal; a true minus, a plus over zero.
pub struct Whole(pub f32);

impl std::fmt::Display for Whole {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let v = self.0;
        let r = v.round();
        let sign = if v > 0.05 {
            "+"
        } else if v < -0.05 {
            "\u{2212}"
        } else {
            ""
        };
        if (v - r).abs() < 0.05 {
            write!(f, "{sign}{:.0}", r.abs())
        } else {
            write!(f, "{sign}{:.1}", v.abs())
        }
    }
}

/// The cut's hatching: lines at 45° (`/`), `step` apart, through every run of tops down to
/// the ceiling at `cy` — each line one segment wherever its pieces meet (no dotted lines
/// at a pixel's runs).
fn hatch(
    b: &mut Brush,
    tops: &[(f32, f32, f32)],
    cy: f32,
    step: f32,
    w: f32,
    color: egui::Color32,
) {
    let (Some(first), Some(last)) = (tops.first(), tops.last()) else {
        return;
    };
    let top = tops.iter().fold(cy, |a, t| a.min(t.2));
    let gap = step * std::f32::consts::SQRT_2;
    // Lines x + y = c, anchored to the screen so they do not crawl as the picture moves.
    let mut c = ((first.0 + top) / gap).floor() * gap;
    let end = last.1 + cy;
    while c <= end {
        let mut run: Option<(f32, f32)> = None;
        for &(x0, x1, y) in tops {
            // Inside the piece where y(x) = c − x lies in [y, cy].
            let a = x0.max(c - cy);
            let z = x1.min(c - y);
            if z <= a {
                continue;
            }
            match run.as_mut() {
                Some(r) if a <= r.1 + 0.01 => r.1 = z,
                _ => {
                    if let Some((ra, rz)) = run.take() {
                        b.segment(pos2(ra, c - ra), pos2(rz, c - rz), w, color, false);
                    }
                    run = Some((a, z));
                }
            }
        }
        if let Some((ra, rz)) = run {
            b.segment(pos2(ra, c - ra), pos2(rz, c - rz), w, color, false);
        }
        c += gap;
    }
}

/// The cut's edge along a run of tops: hot red, with Night's bloom.
fn edge(b: &mut Brush, pts: &[Pos2], p: &TerminusInk, glow: f32, k: f32) {
    if pts.len() < 2 {
        return;
    }
    if glow > 0.0 {
        b.glow_polyline(
            pts,
            k,
            p.red_hi,
            with_alpha(p.red, 0.25 * glow),
            2.4 * k * glow,
        );
    } else {
        b.polyline(pts, k, p.red_hi);
    }
}

/// The short-term loudness's line, with Night's bloom.
fn loud_line(b: &mut Brush, pts: &[Pos2], p: &TerminusInk, glow: f32, k: f32) {
    if pts.len() < 2 {
        return;
    }
    if glow > 0.0 {
        b.glow_polyline(
            pts,
            1.8 * k,
            p.loud,
            with_alpha(p.loud, 0.2 * glow),
            1.6 * k * glow,
        );
    } else {
        b.polyline(pts, 1.8 * k, p.loud);
    }
}

/// Each group of the row under the glass: its x range (screen), the number it carries (the
/// bar, 1-based, or the seconds ago), the deepest reduction in it and where in the song
/// that was. Bars too narrow for a figure go in groups (every second, fourth… bar).
#[allow(clippy::too_many_arguments)]
fn groups(
    st: &State,
    song: &SongCtx,
    strips: &[super::Strip],
    bars: &[(i64, f64)],
    music: Rect,
    mut f: impl FnMut(f32, f32, i64, Option<(f32, Option<i64>)>),
) {
    let deepest = |x0: f32, x1: f32| {
        let mut out: Option<(f32, Option<i64>)> = None;
        for sp in strips
            .iter()
            .filter(|sp| sp.x1 > x0 + 0.01 && sp.x0 < x1 - 0.01)
        {
            if out.is_none_or(|(g, _)| sp.col.gr_db > g) {
                out = Some((sp.col.gr_db, sp.col.tick));
            }
        }
        out
    };
    match st.view {
        View::Song => {
            let len = st.song_len.max(1.0);
            let bar_w = song.bar as f32 / len as f32 * (PX1 - PX0);
            let every = (34.0 / bar_w.max(0.1)).ceil().max(1.0) as i64;
            let x_of = |t: f64| music.left() + ((t - st.song_start) / len) as f32 * music.width();
            for (i, &(bar, at)) in bars.iter().enumerate() {
                if bar.rem_euclid(every) != 0 {
                    continue;
                }
                let Some(&(_, next)) = bars[i + 1..].iter().find(|(b, _)| b.rem_euclid(every) == 0)
                else {
                    continue;
                };
                let (x0, x1) = (x_of(at), x_of(next));
                let mid = (x0 + x1) * 0.5;
                if mid < music.left() || mid > music.right() {
                    continue;
                }
                f(x0, x1, bar + 1, deepest(x0, x1));
            }
        }
        View::Live => {
            let step = live_step(st.span_s);
            let n = (st.span_s / step).round() as i64;
            let w = music.width() * step / st.span_s;
            for j in (0..n).rev() {
                let x1 = music.right() - j as f32 * w;
                let x0 = x1 - w;
                f(x0, x1, -((j + 1) as f32 * step) as i64, deepest(x0, x1));
            }
        }
    }
}

/// The row under the glass: each bar's number and its deepest cut; a click on a cut moves
/// the playhead there (Cantus).
#[allow(clippy::too_many_arguments)]
fn cuts(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &TerminusInk,
    song: &SongCtx,
    strips: &[super::Strip],
    bars: &[(i64, f64)],
    music: Rect,
) {
    let k = m.k;
    let bx = |x: f32| PX0 + (x - music.left()) / k;
    let mut most = 0.0f32;
    groups(st, song, strips, bars, music, |_, _, _, d| {
        if let Some((g, _)) = d {
            most = most.max(g);
        }
    });
    let mut cut = std::mem::take(&mut st.face.cuts);
    cut.clear();
    let (row1, row2) = (LY1 + 14.0, LY1 + 30.0);
    let live = st.view == View::Live;
    with_brush(ui.painter(), |b| {
        let label = sans(11.0, p.g_dim, Weight::Regular);
        let first = if live {
            "face.terminus.secs"
        } else {
            "face.terminus.bar"
        };
        put(
            b,
            s,
            m,
            &label,
            (PX0 - 7.0, row1),
            egui::Align::Max,
            Src::Key(first),
        );
        put(
            b,
            s,
            m,
            &label,
            (PX0 - 7.0, row2),
            egui::Align::Max,
            Src::Key("face.terminus.cut"),
        );
        let num = mono(11.0, p.g_dim);
        groups(st, song, strips, bars, music, |x0, x1, n, d| {
            let x = bx((x0 + x1) * 0.5);
            let (sign, a) = if n < 0 { ("\u{2212}", -n) } else { ("", n) };
            super::with_fmt(format_args!("{sign}{a}"), |t| {
                put(b, s, m, &num, (x, row1), egui::Align::Center, Src::Str(t));
            });
            if let Some((g, tick)) = d {
                let deep = most > 0.05 && g >= most - 0.05;
                let ink = if deep { p.red_hi } else { p.g_ink };
                super::with_fmt(format_args!("{}", Cut(g)), |t| {
                    put(
                        b,
                        s,
                        m,
                        &mono(11.0, ink),
                        (x, row2),
                        egui::Align::Center,
                        Src::Str(t),
                    );
                });
                cut.push((m.r(x - 20.0, row2 - 11.0, 40.0, 15.0), tick));
            }
        });
    });
    st.face.now.cuts = cut.len();
    st.face.now.deepest = most;
    let row = m.r(PX0 - 20.0, row2 - 12.0, PX1 - PX0 + 40.0, 17.0);
    let resp = ui.interact(row, ui.id().with("terminus-cuts"), Sense::click());
    let at = resp.hover_pos();
    let hit = at.and_then(|h| cut.iter().find(|(r, t)| t.is_some() && r.contains(h)));
    if song.can_seek {
        if let Some(&(_, Some(tick))) = hit {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            if resp.clicked() {
                if let Some((app, _, _)) = host.daw() {
                    app.seek(Ticks(tick));
                }
            }
        }
    }
    if resp.hovered() {
        hint::set_text(
            ui.ctx(),
            frame::tr("face.terminus.cut"),
            frame::tr("face.terminus.cuts_tip"),
            Caps::NONE,
        );
    }
    st.face.cuts = cut;
}

/// A cut as the row prints it: `−4.5`, or `0.0` when nothing was taken.
struct Cut(f32);

impl std::fmt::Display for Cut {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.0 > 0.05 {
            write!(f, "\u{2212}{:.1}", self.0)
        } else {
            f.write_str("0.0")
        }
    }
}

/// The glass's head: Live | Song, then the song's Follow, Whole song and Forget, or the
/// live view's span and Freeze; at its right the legend — or, in its place, what the
/// pointer is over, a warning, the match gain or a frozen picture.
#[allow(clippy::too_many_arguments)]
fn head(
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &TerminusInk,
    ls: &LimSettings,
    tel: &[f32; 64],
    hovering: bool,
) {
    let views = [Src::Key("lim.view.live"), Src::Key("lim.view.song")];
    let tips = ["lim.view.live_tip", "lim.view.song_tip"];
    let now = (st.view == View::Song) as usize;
    let mut hits = [Rect::NOTHING; 2];
    let id = ui.id().with("terminus-view");
    let name = frame::tr("lim.card.history");
    // The views as wide as their words need (Spanish's «Canción»); the keys after them move
    // by what they grow.
    let vw = with_brush(ui.painter(), |b| {
        let words = sans(11.5, p.ink, Weight::SemiBold);
        let w = views.map(|v| text_w(b, s, m, &words, v));
        (2.0 * (w[0].max(w[1]) + 16.0)).max(98.0)
    });
    let dx = vw - 98.0;
    let (_, clicked) = seg_ui(
        ui,
        s,
        m,
        p,
        id,
        name,
        (154.0, 52.0, vw, 22.0),
        &views,
        &tips,
        now,
        &mut hits,
    );
    if let Some(i) = clicked {
        st.view = if i == 0 { View::Live } else { View::Song };
    }
    st.face.hits.views = hits;
    // Where the head's keys end (board x): its words keep clear of them.
    let mut end = 474.0 + dx;
    match st.view {
        View::Song => {
            // The keys as wide as their words need (Spanish's «Toda la canción»).
            let (ww, fw) = with_brush(ui.painter(), |b| {
                let w = |key| {
                    let words = sans(11.0, p.ink, Weight::SemiBold);
                    text_w(b, s, m, &words, Src::Key(key)) + 18.0
                };
                (
                    w("lim.whole_song").max(82.0),
                    w("lim.forget_song").max(56.0),
                )
            });
            end = 348.0 + dx + ww + fw;
            let r = act_ui(
                ui,
                s,
                m,
                p,
                "follow",
                (258.0 + dx, 52.0, 78.0, 22.0),
                Src::Key("lim.follow"),
                (st.follow, true, 11.5),
                (frame::tr("lim.follow"), frame::tr("lim.follow_tip")),
            );
            if r.clicked() {
                st.follow = !st.follow;
            }
            st.face.hits.follow = r.rect;
            let r = act_ui(
                ui,
                s,
                m,
                p,
                "whole",
                (342.0 + dx, 52.0, ww, 22.0),
                Src::Key("lim.whole_song"),
                (false, false, 11.0),
                (frame::tr("lim.whole_song"), frame::tr("lim.whole_song_tip")),
            );
            if r.clicked() {
                if let (Some((&a, _)), Some((&b, _))) =
                    (st.song.first_key_value(), st.song.last_key_value())
                {
                    st.follow = false;
                    st.song_start = (a * BUCKET) as f64;
                    st.song_len = (((b - a + 1) * BUCKET) as f64).max(PPQ as f64 * 4.0);
                }
            }
            st.face.hits.whole = r.rect;
            let r = act_ui(
                ui,
                s,
                m,
                p,
                "forget",
                (348.0 + dx + ww, 52.0, fw, 22.0),
                Src::Key("lim.forget_song"),
                (false, false, 11.0),
                (
                    frame::tr("lim.forget_song"),
                    frame::tr("lim.forget_song_tip"),
                ),
            );
            if r.clicked() {
                st.song.clear();
                st.song_rev += 1;
            }
            st.face.hits.forget = r.rect;
        }
        View::Live => {
            let spans = [Src::Str("6 s"), Src::Str("20 s"), Src::Str("60 s")];
            let tips = ["lim.span"; 3];
            let now = SPANS.iter().position(|v| *v == st.span_s).unwrap_or(0);
            let mut hits = [Rect::NOTHING; 3];
            let id = ui.id().with("terminus-span");
            let name = frame::tr("lim.span");
            let (_, clicked) = seg_ui(
                ui,
                s,
                m,
                p,
                id,
                name,
                (258.0 + dx, 52.0, 128.0, 22.0),
                &spans,
                &tips,
                now,
                &mut hits,
            );
            if let Some(i) = clicked {
                st.span_s = SPANS[i];
            }
            st.face.hits.spans = hits;
            let frozen = st.frozen_at.is_some();
            let r = act_ui(
                ui,
                s,
                m,
                p,
                "freeze",
                (392.0 + dx, 52.0, 82.0, 22.0),
                Src::Key("lim.freeze"),
                (frozen, true, 11.5),
                (frame::tr("lim.freeze"), frame::tr("lim.freeze_tip")),
            );
            if r.clicked() {
                st.frozen_at = if frozen {
                    None
                } else {
                    Some(st.face.now.end.unwrap_or(st.total))
                };
            }
            st.face.hits.freeze = r.rect;
        }
    }

    // The head's right: one thing at a time, the legend when nothing else speaks.
    let (right, base) = (GX + GW - 10.0, GY + 23.0);
    let room = right - end - 10.0;
    let near_clip = ls.lookahead_ms * ls.style.spec().ramp < 0.1;
    let frozen = st.view == View::Live && st.frozen_at.is_some();
    with_brush(ui.painter(), |b| {
        let words = |c| sans(11.0, c, Weight::Regular);
        let say = |b: &mut Brush, c, src: Src<'_>| {
            words(c).put(b, s, m, (right, base), room, Align2::RIGHT_CENTER, src);
        };
        if hovering {
            say(b, p.g_ink, Src::Str(&st.words.hover_text));
        } else if near_clip {
            say(b, p.red_hi, Src::Key("lim.near_clip"));
        } else if ls.monitor == Monitor::Match {
            let name = frame::tr("lim.monitor.2");
            super::with_fmt(
                format_args!("{name}  {} dB", super::Db(tel[T_MATCH])),
                |t| {
                    say(b, p.g_ink, Src::Str(t));
                },
            );
        } else if frozen {
            say(b, p.g_ink, Src::Key("lim.frozen"));
        } else {
            let mut lx = right;
            let k = m.k;
            for kind in 0..3 {
                let (key, sw) = match kind {
                    0 => ("face.terminus.clipped", 0),
                    1 => ("face.terminus.cut", 1),
                    _ => ("face.terminus.output", 2),
                };
                let w = put(
                    b,
                    s,
                    m,
                    &words(p.g_ink),
                    (lx, base),
                    egui::Align::Max,
                    Src::Key(key),
                );
                let r = m.r(lx - w - 18.0, GY + 14.0, 13.0, 10.0);
                match sw {
                    0 => b.rrect(r, 1.5 * k, Fill::Solid(p.amber)),
                    1 => {
                        b.rrect(r, 1.5 * k, Fill::Solid(with_alpha(p.red, 0.18)));
                        hatch(
                            b,
                            &[(r.left(), r.right(), r.top())],
                            r.bottom(),
                            4.0 * k,
                            1.0 * k,
                            with_alpha(p.red, 0.9),
                        );
                        b.rrect_stroke(r, 1.5 * k, 0.7 * k, p.red);
                    }
                    _ => b.rrect(r, 1.5 * k, Fill::Solid(with_alpha(p.wave, 0.75))),
                }
                lx -= w + 27.0;
            }
        }
    });
}

/// The meters' glass: the reduction now per channel hanging from 0 with the deepest held,
/// the two output true peaks with their held marks under the ceiling, each pair on its own
/// scale; under them the deepest reduction and the highest peak. A click forgets the holds.
pub(super) fn meters(
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &TerminusInk,
    ls: &LimSettings,
) {
    let (x, y, w, h) = (866.0, GY, 118.0, GH);
    let (my0, my1) = (y + 32.0, y + h - 38.0);
    let (gx, ox) = (x + 28.0, x + 62.0);
    let ry = |d: f32| my0 + (my1 - my0) * d.clamp(0.0, 12.0) / 12.0;
    let oy = |d: f32| my0 + (my1 - my0) * d.clamp(0.0, 30.0) / 30.0;
    let k = m.k;
    let glow = bloom(p);
    let deepest = st.max_gr.max(0.0);
    let highest = st.max_tp;
    with_brush(ui.painter(), |b| {
        let head = sans(11.5, p.g_ink, Weight::SemiBold);
        put(
            b,
            s,
            m,
            &head,
            (gx + 11.0, y + 20.0),
            egui::Align::Center,
            Src::Key("face.terminus.gr"),
        );
        put(
            b,
            s,
            m,
            &head,
            (ox + 13.0, y + 20.0),
            egui::Align::Center,
            Src::Key("face.terminus.out"),
        );
        let num = mono(11.0, p.g_dim);
        for d in [0.0f32, 3.0, 6.0, 9.0, 12.0] {
            let yy = m.p(0.0, ry(d)).y;
            b.hline(m.p(gx - 4.0, 0.0).x, m.p(gx - 1.0, 0.0).x, yy, k, p.g_dim);
            super::with_fmt(format_args!("{}", Whole(-d)), |t| {
                put(
                    b,
                    s,
                    m,
                    &num,
                    (gx - 6.0, ry(d) + 4.0),
                    egui::Align::Max,
                    Src::Str(t),
                );
            });
        }
        for d in [0.0f32, 6.0, 12.0, 18.0, 24.0, 30.0] {
            super::with_fmt(format_args!("{}", Whole(-d)), |t| {
                put(
                    b,
                    s,
                    m,
                    &num,
                    (x + w - 4.0, oy(d) + 4.0),
                    egui::Align::Max,
                    Src::Str(t),
                );
            });
        }
        // The reduction, per channel.
        for (ch, gr) in st.meter_gr.iter().enumerate() {
            let bx = gx + ch as f32 * 12.0;
            b.rrect(
                m.r(bx, my0, 10.0, my1 - my0),
                2.0 * k,
                Fill::Solid(p.meter_ground),
            );
            let now = gr.max(0.0);
            if now > 0.02 {
                if glow > 0.0 {
                    let r = m.r(bx - 1.0, my0 - 1.0, 12.0, ry(now) - my0 + 3.0);
                    b.rrect(r, 2.0 * k, Fill::Solid(with_alpha(p.red, 0.25 * glow)));
                }
                let r = m.r(bx + 1.0, my0, 8.0, ry(now) - my0);
                b.rrect(r, k, Fill::V(p.red, mix(p.red, p.black, 0.25)));
            }
            if deepest > 0.02 {
                let yy = m.p(0.0, ry(deepest)).y;
                b.hline(m.p(bx, 0.0).x, m.p(bx + 10.0, 0.0).x, yy, 1.6 * k, p.red_hi);
            }
        }
        // The output's true peaks, per channel, and the ceiling over them.
        for (ch, (lv, hold)) in st.meter_out.iter().zip(&st.hold).enumerate() {
            let bx = ox + ch as f32 * 14.0;
            b.rrect(
                m.r(bx, my0, 12.0, my1 - my0),
                2.0 * k,
                Fill::Solid(p.meter_ground),
            );
            let lv = *lv;
            if lv > -30.0 {
                let top = oy(-lv);
                let r = m.r(bx + 1.0, top, 10.0, my1 - top);
                b.rrect(r, k, Fill::V(p.meter0, p.meter1));
            }
            let held = hold.0;
            if held > -30.0 {
                let yy = m.p(0.0, oy(-held)).y;
                b.hline(m.p(bx, 0.0).x, m.p(bx + 12.0, 0.0).x, yy, 1.6 * k, p.white);
            }
        }
        let cy = m.p(0.0, oy(-ls.ceiling_db) - 1.6).y;
        b.hline(
            m.p(ox - 3.0, 0.0).x,
            m.p(ox + 29.0, 0.0).x,
            cy,
            1.6 * k,
            p.red,
        );
        let lr = sans(11.0, p.g_dim, Weight::Regular);
        for (lx, lab) in [
            (gx + 5.0, "L"),
            (gx + 17.0, "R"),
            (ox + 6.0, "L"),
            (ox + 20.0, "R"),
        ] {
            put(
                b,
                s,
                m,
                &lr,
                (lx, my1 + 13.0),
                egui::Align::Center,
                Src::Str(lab),
            );
        }
        super::with_fmt(format_args!("{}", Cut(deepest)), |t| {
            let at = (gx + 11.0, my1 + 29.0);
            put(
                b,
                s,
                m,
                &mono(11.5, p.red_hi),
                at,
                egui::Align::Center,
                Src::Str(t),
            );
        });
        super::with_fmt(format_args!("{}", super::Db(highest)), |t| {
            let at = (ox + 13.0, my1 + 29.0);
            put(
                b,
                s,
                m,
                &mono(11.5, p.g_ink),
                at,
                egui::Align::Center,
                Src::Str(t),
            );
        });
    });
    let rect = m.r(x, y, w, h);
    let resp = ui.interact(rect, ui.id().with("terminus-meters"), Sense::click());
    if resp.clicked() {
        st.reset_holds();
    }
    if resp.hovered() {
        hint::set_text(
            ui.ctx(),
            frame::tr("lim.card.meters"),
            frame::tr("face.terminus.meters_tip"),
            Caps::NONE,
        );
    }
    st.face.hits.meters = rect;
    st.face.now.held_gr = deepest;
    st.face.now.held_tp = highest;
}
