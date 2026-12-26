//! The algorithm face's liquid crystal (the board's `lcd`, `graph`, `grid` and `spectrum`)
//! and its morph square: the patch as rings and wires — or as the matrix — over the partials
//! those wires make at the strike.

use super::{law, line, mono_bold, put, sans, tw, Face, Hits};
use crate::app::CantusApp;
use crate::i18n::{t, tf};
use crate::kit::color::{mix, with_alpha};
use crate::kit::hint::{self, Caps};
use crate::kit::menu::Item;
use crate::kit::skin::boards::ModulusInk;
use crate::kit::text::Src;
use crate::kit::{with_brush, Brush, Fill, State, Style};
use crate::views::fx::board::Map;
use crate::views::inst::fm::graph::{freq_text, Topo};
use crate::views::inst::wavetable::parts;
use cantus_core::inst::fm::{matrix_key, GUARDS, NAMES, OPS, OP_KEYS, OUT_OFF, QUALITIES};
use cantus_core::inst::modulation::connections;
use cantus_core::{NativeSpec, TrackId};
use cantus_dsp::modulus::tel;
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect, Sense, Vec2};
use std::f32::consts::{FRAC_PI_2, TAU};

/// What the engine reports, and whether a note sounds (the arcs and the lit key stop at rest).
pub struct Live {
    pub sounding: bool,
    pub tele: [f32; cantus_engine::inst::TELEMETRY_LEN],
}

/// The screen on the board: x, y, width, height.
const LX: f32 = 20.0;
const LY: f32 = 74.0;
const LW: f32 = 540.0;
const LH: f32 = 446.0;

/// The liquid crystal (Display::Lcd, the board's `lcd`): a bezel, the green ground, its
/// film's soft light along the top. Returns the glass (screen).
fn lcd(b: &mut Brush, m: &Map, p: &ModulusInk, (x, y, w, h): (f32, f32, f32, f32), r: f32) -> Rect {
    let k = m.k;
    b.rrect(
        m.r(x - 4.0, y - 4.0, w + 8.0, h + 8.0),
        (r + 3.0) * k,
        Fill::Solid(mix(p.edge, p.black, 0.2)),
    );
    let glass = m.r(x, y, w, h);
    b.rrect(glass, r * k, Fill::V(p.lcd, p.lcd_lo));
    b.rrect(
        m.r(x + 1.0, y + 1.0, w - 2.0, h * 0.35),
        r * k,
        Fill::V(with_alpha(p.white, 0.16), with_alpha(p.white, 0.0)),
    );
    b.rrect_stroke(glass.shrink(0.5 * k), r * k, k, with_alpha(p.black, 0.35));
    glass
}

/// A number on the glass you drag: up or right to increase, Shift for fine, double-click
/// for its default; a drag is one undo step, a source dropped on it modulates it.
#[allow(clippy::too_many_arguments)]
fn drag_num(
    app: &mut CantusApp,
    ui: &egui::Ui,
    track: TrackId,
    spec: &NativeSpec,
    key: &'static str,
    rect: Rect,
    (lo, hi): (f32, f32),
    per_px: f32,
    k: f32,
) -> egui::Response {
    let resp = ui.interact(
        rect,
        egui::Id::new(("modulus-algo-num", track.0, key)),
        Sense::click_and_drag(),
    );
    resp.widget_info(|| {
        egui::WidgetInfo::labeled(
            egui::WidgetType::DragValue,
            true,
            spec.kind
                .param(key)
                .map_or(key.to_string(), |i| t(i.label_key)),
        )
    });
    if resp.dragged() {
        let fine = if ui.input(|i| i.modifiers.shift) {
            0.2
        } else {
            1.0
        };
        let d = resp.drag_delta();
        let v = spec.get(key);
        let nv = (v + (d.x - d.y) / k * per_px * fine).clamp(lo, hi);
        if nv != v {
            app.set_inst_value(track, key, nv, true);
        }
    }
    if resp.drag_stopped() {
        app.end_gesture();
    }
    if let Some(src) = resp.dnd_release_payload::<&'static str>() {
        app.connect_modulation(track, *src, key);
    }
    resp
}

/// A number on its wire (the board's `pill`): a pale box, framed in the modulation's violet
/// where a source reaches it, its figures in the mono at 600. `r` on screen.
#[allow(clippy::too_many_arguments)]
fn pill(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &ModulusInk,
    r: Rect,
    text: &str,
    (framed, size): (bool, f32),
    st: State,
) {
    let k = m.k;
    let ground = if st.hovered {
        mix(p.lcd, p.white, 0.5)
    } else {
        mix(p.lcd, p.white, 0.35)
    };
    b.rrect(r, 3.0 * k, Fill::Solid(ground));
    if framed {
        b.rrect_stroke(r, 3.0 * k, 2.2 * k, p.lcd_violet);
    } else {
        b.rrect_stroke(r, 3.0 * k, 1.2 * k, p.lcd_ink);
    }
    mono_bold(size, p.lcd_ink).put_in(b, s, m.tk, r, egui::Align::Center, Src::Str(text));
    if st.focused {
        crate::kit::focus_ring(b, r, 3.0 * k, s);
    }
}

/// The source that reaches `key`, by name (a macro's own, a chip's word), if one does.
fn source_of(spec: &NativeSpec, key: &str) -> Option<String> {
    use cantus_core::inst::modulation::MACRO_KEYS;
    let c = connections(spec).find(|c| c.on && c.dst == key)?;
    let src = c.src;
    Some(match MACRO_KEYS.iter().position(|m| *m == src) {
        Some(i) => crate::views::inst::frame::macro_names(spec, &[i])
            .pop()
            .unwrap_or_default(),
        None => crate::views::inst::frame::source_label(src),
    })
}

/// Where the operators stand on the patch.
struct Places {
    at: [(f32, f32); OPS],
    spare: [bool; OPS],
    /// The rings' radius, and whether each wire's number sits on it with its words beside
    /// (two rows of big rings, the board) or alone on the curve.
    r: f32,
    inline: bool,
    spares: Vec<usize>,
}

/// The patch's own column (board x) and the OUT bar's top (board y).
const MAIN: (f32, f32) = (50.0, 442.0);
const OUT_Y: f32 = 318.0;

/// Lay the operators out by depth: the heard ones on the bottom row over OUT, evenly spaced,
/// each modulator over the mean of its targets, pushed apart; the unused on the shelf. Two
/// rows take the board's big rings (radius 32, the carriers at y 244, the modulators at
/// 124); deeper patches and crowded rows take smaller ones.
fn place(tp: &Topo) -> Places {
    let mut depth = [0usize; OPS];
    for _ in 0..OPS {
        for s in 0..OPS {
            for t in 0..s {
                if tp.m[s][t] != 0.0 && !tp.carrier(s) {
                    depth[s] = depth[s].max(depth[t] + 1);
                }
            }
            if !tp.carrier(s) && depth[s] == 0 && tp.used(s) {
                depth[s] = 1;
            }
        }
    }
    let used: Vec<usize> = (0..OPS).filter(|o| tp.used(*o)).collect();
    let rows = used.iter().map(|o| depth[*o]).max().unwrap_or(0) + 1;
    let widest = (0..rows)
        .map(|d| used.iter().filter(|o| depth[**o] == d).count())
        .max()
        .unwrap_or(1)
        .max(1);
    // Deeper patches start higher (the top ring 84 points down, the board's two rows 92) and
    // keep 26 points between rings: a wire long enough for its arrow.
    let top = if rows <= 2 { 92.0 } else { 84.0 };
    let by_rows = if rows <= 2 {
        32.0
    } else {
        (OUT_Y - 42.0 - top - 26.0 * (rows as f32 - 1.0)) / (2.0 * rows as f32)
    };
    let by_cols = (MAIN.1 - MAIN.0) / widest as f32 * 0.5 - 8.0;
    let r = by_rows.min(by_cols).clamp(10.0, 32.0);
    let inline = rows <= 2 && r >= 26.0;
    let y_car = OUT_Y - 42.0 - r;
    let pitch = if rows > 1 {
        (y_car - (top + r)) / (rows as f32 - 1.0)
    } else {
        0.0
    };
    let y = |d: usize| y_car - d as f32 * pitch;
    let mut at = [(0.0, 0.0); OPS];
    let carriers: Vec<usize> = used.iter().copied().filter(|o| depth[*o] == 0).collect();
    let wide = MAIN.1 - MAIN.0;
    for (i, o) in carriers.iter().enumerate() {
        at[*o] = (
            MAIN.0 + wide * (i as f32 + 0.5) / carriers.len() as f32,
            y(0),
        );
    }
    let gap = 2.0 * r + 28.0;
    for d in 1..rows {
        let mut row: Vec<(f32, usize)> = used
            .iter()
            .copied()
            .filter(|o| depth[*o] == d)
            .map(|s| {
                let xs: Vec<f32> = (0..s)
                    .filter(|t| tp.m[s][*t] != 0.0 && depth[*t] < d)
                    .map(|t| at[t].0)
                    .collect();
                let x = if xs.is_empty() {
                    (MAIN.0 + MAIN.1) * 0.5
                } else {
                    xs.iter().sum::<f32>() / xs.len() as f32
                };
                (x, s)
            })
            .collect();
        row.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        let want: f32 = row.iter().map(|q| q.0).sum::<f32>() / row.len().max(1) as f32;
        for i in 1..row.len() {
            row[i].0 = row[i].0.max(row[i - 1].0 + gap);
        }
        let have: f32 = row.iter().map(|q| q.0).sum::<f32>() / row.len().max(1) as f32;
        for (x, s) in row {
            let x = (x + want - have).clamp(MAIN.0 + r, MAIN.1 - r);
            at[s] = (x, y(d));
        }
    }
    let mut spare = [false; OPS];
    let spares: Vec<usize> = (0..OPS).filter(|o| !tp.used(*o)).collect();
    let pitch = if spares.len() <= 5 {
        37.0
    } else {
        180.0 / (spares.len() - 1) as f32
    };
    for (i, o) in spares.iter().enumerate() {
        spare[*o] = true;
        at[*o] = (518.0, 118.0 + i as f32 * pitch);
    }
    Places {
        at,
        spare,
        r,
        inline,
        spares,
    }
}

/// A cubic Bézier, sampled.
fn bezier(q: [Pos2; 4], n: usize) -> Vec<Pos2> {
    (0..=n)
        .map(|i| {
            let t = i as f32 / n as f32;
            let u = 1.0 - t;
            let w = [u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t];
            pos2(
                w[0] * q[0].x + w[1] * q[1].x + w[2] * q[2].x + w[3] * q[3].x,
                w[0] * q[0].y + w[1] * q[1].y + w[2] * q[2].y + w[3] * q[3].y,
            )
        })
        .collect()
}

/// An arrowhead (the board's: 10 wide, 8 long) with its tip at `tip`, pointing along `dir`.
fn arrow(b: &mut Brush, k: f32, tip: Pos2, dir: Vec2, ink: Color32) {
    let n = vec2(-dir.y, dir.x);
    b.polygon(
        &[
            tip,
            tip - dir * 8.0 * k + n * 5.0 * k,
            tip - dir * 8.0 * k - n * 5.0 * k,
        ],
        ink,
    );
}

/// A wire from operator `a` to `z` (screen centres, ring radius `rr`): straight down when one
/// stands over the other, else a curve (sideways and dashed for a back edge, which reads the
/// previous sample); it stops 7 points off each ring (the loudness arc's room; 11 off a
/// selected one) and ends in an arrow. Returns the visible part's two ends and its middle.
#[allow(clippy::too_many_arguments)]
fn wire(
    b: &mut Brush,
    k: f32,
    ink: Color32,
    (a, z): (Pos2, Pos2),
    rr: f32,
    from_selected: bool,
    back: bool,
) -> (Pos2, Pos2, Pos2) {
    let off_a = rr + if from_selected { 11.0 } else { 7.0 } * k;
    let off_z = rr + 7.0 * k;
    if !back && (a.x - z.x).abs() < 0.5 && a.y < z.y {
        let s = pos2(a.x, a.y + off_a);
        let e = pos2(z.x, z.y - off_z);
        b.segment(s, e - vec2(0.0, 7.0 * k), 2.4 * k, ink, false);
        arrow(b, k, e, vec2(0.0, 1.0), ink);
        // Its number 57/120 of the way down (the board's: the same whether the upper ring is
        // ringed twice or not).
        return (s, e, pos2(a.x, a.y + (z.y - a.y) * 0.475));
    }
    let ctrl = if (a.y - z.y).abs() < 0.5 {
        // Two operators on one row: an arch over it, clear of the rings between, its top
        // (three quarters of the handles' height) 30 points over the rings so the number on
        // it leaves both legs seen.
        let h = (rr + 30.0 * k) / 0.75;
        [a - vec2(0.0, h), z - vec2(0.0, h)]
    } else if back {
        let side = if a.x <= z.x { -1.0 } else { 1.0 };
        let dx = side * (rr + 30.0 * k);
        [a + vec2(dx, 0.0), z + vec2(dx, 0.0)]
    } else {
        [
            a + vec2(0.0, (z.y - a.y) * 0.5),
            z - vec2(0.0, (z.y - a.y) * 0.5),
        ]
    };
    let pts = bezier([a, ctrl[0], ctrl[1], z], 40);
    let first = pts.iter().position(|q| q.distance(a) > off_a).unwrap_or(0);
    let last = pts
        .iter()
        .rposition(|q| q.distance(z) > off_z)
        .unwrap_or(pts.len() - 1)
        .max(first + 1)
        .min(pts.len() - 1);
    let seen = &pts[first..=last];
    let e = seen[seen.len() - 1];
    let dir = (e - seen[seen.len().saturating_sub(3)]).normalized();
    let body: Vec<Pos2> = seen
        .iter()
        .copied()
        .filter(|q| q.distance(e) > 7.0 * k)
        .collect();
    if back {
        b.dashed(&body, 2.4 * k, ink, 5.0 * k, 4.0 * k);
    } else {
        b.polyline(&body, 2.4 * k, ink);
    }
    arrow(b, k, e, dir, ink);
    (seen[0], e, seen[seen.len() / 2])
}

/// An operator (the board's `ring`): its letter and its ratio inside, the carriers filled,
/// the selected one ringed twice, how loud it is now a blue arc clockwise from the top; a
/// spare one small and dim, its letter only. `c` and `rr` on screen.
#[allow(clippy::too_many_arguments)]
fn ring(
    ctx: &egui::Context,
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &ModulusInk,
    (c, rr): (Pos2, f32),
    (letter, ratio): (&str, &str),
    (carrier, selected, spare, muted): (bool, bool, bool, bool),
    amp: f32,
    left_free: bool,
) {
    let k = m.k;
    let ink = if spare || muted { p.lcd_dim } else { p.lcd_ink };
    if selected {
        b.circle_stroke(c, rr + 9.5 * k, 1.4 * k, p.lcd_ink);
    }
    if amp > 0.0 {
        let a0 = -FRAC_PI_2;
        b.arc(
            c,
            rr + 4.6 * k,
            a0,
            a0 + TAU * amp.min(1.0),
            4.0 * k,
            p.lcd_blue,
            false,
        );
    }
    let fill = if carrier && !spare {
        mix(p.lcd_lo, p.lcd_ink, p.carr)
    } else {
        mix(p.lcd, p.white, 0.18)
    };
    b.circle(c, rr, Fill::Solid(fill));
    b.circle_stroke(c, rr, if spare { 1.4 } else { 2.6 } * k, ink);
    let g = rr / k / 32.0;
    if spare {
        let wd = super::cond(12.5, ink, 0.0, false);
        wd.put_in(
            b,
            s,
            m.tk,
            Rect::from_center_size(c, Vec2::splat(2.0 * rr)),
            egui::Align::Center,
            Src::Str(letter),
        );
        return;
    }
    let big = (21.0 * g).max(13.0);
    let ctr =
        |dy: f32, h: f32| Rect::from_center_size(c + vec2(0.0, dy * k), vec2(2.0 * rr, h * k));
    if g >= INSIDE {
        // The letter's baseline 1 point under the centre, the ratio's 19 (the board's), both
        // scaled with the ring.
        super::cond(big, ink, 0.0, false).put_in(
            b,
            s,
            m.tk,
            ctr(g - big * 0.36, big * 1.6),
            egui::Align::Center,
            Src::Str(letter),
        );
        // The ratio inside the ring, on its chord 19 points down less the stroke's room.
        let size = (12.5 * g).max(10.0);
        let chord = 2.0
            * ((rr / k).powi(2) - (19.0 * g - size * 0.36).powi(2))
                .max(0.0)
                .sqrt()
            - 8.0;
        // Never under 9 points: from INSIDE up the widest ratio («×14.00») fits at that.
        let least = (9.0 / size).min(1.0);
        let wd = super::fitted_to(
            ctx,
            s,
            m,
            mono_bold(size, ink),
            Src::Str(ratio),
            chord,
            least,
        );
        wd.put_in(
            b,
            s,
            m.tk,
            ctr(19.0 * g - size * 0.36, size * 1.5),
            egui::Align::Center,
            Src::Str(ratio),
        );
    } else {
        // A small ring (a deep stack): the ratio left of it where the row leaves room, the
        // right kept for the index beside the wire under it; in a crowded row the letter
        // alone (the help line says the ratio).
        super::cond(big, ink, 0.0, false).put_in(
            b,
            s,
            m.tk,
            ctr(0.0, big * 1.6),
            egui::Align::Center,
            Src::Str(letter),
        );
        if left_free {
            let at = Rect::from_min_size(c + vec2(-rr - 62.0 * k, -8.0 * k), vec2(56.0, 16.0) * k);
            mono_bold(11.0, ink).put_in(b, s, m.tk, at, egui::Align::Max, Src::Str(ratio));
        }
    }
}

/// Whether a small ring's ratio has room on its left: 64 points clear of the glass's edge
/// and of any ring on its row.
fn left_free(pl: &Places, o: usize) -> bool {
    let (x, y) = pl.at[o];
    let edge = x - pl.r;
    edge - 64.0 >= LX + 4.0
        && (0..OPS).all(|q| {
            q == o
                || pl.spare[q]
                || (pl.at[q].1 - y).abs() > pl.r * 2.0
                || pl.at[q].0 > x
                || pl.at[q].0 + pl.r <= edge - 64.0
        })
}

/// The ring's scale (radius / 32) from which its ratio fits inside it.
const INSIDE: f32 = 0.7;

/// A number on the patch: its key, where (screen), its text, the edge it belongs to (none
/// for an output level), the operator whose words go beside it (an inline index).
struct Num {
    key: &'static str,
    at: Pos2,
    text: String,
    edge: Option<(usize, usize)>,
    beside: bool,
}

/// The patch (the board's `graph`): OUT, the wires and their numbers, the rings, the shelf
/// of spare operators, the loudness arcs' key; every gesture of the classic graph.
#[allow(clippy::too_many_arguments)]
fn graph(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &ModulusInk,
    face: &mut Face,
    track: TrackId,
    spec: &NativeSpec,
    live: &Live,
) {
    let ctx = ui.ctx().clone();
    let k = m.k;
    let tp = Topo::of(spec);
    let pl = place(&tp);
    let rr = m.s(pl.r);
    let sel = app.inst.fm.selected;
    let pos: [Pos2; OPS] = std::array::from_fn(|o| m.p(pl.at[o].0, pl.at[o].1));
    let radius = |o: usize| if pl.spare[o] { m.s(14.0) } else { rr };
    let out_bar = m.r(36.0, OUT_Y, 420.0, 14.0);
    let heard = (0..OPS)
        .filter(|o| tp.carrier(*o) && !pl.spare[*o])
        .count()
        .max(1);
    let out_w = ((MAIN.1 - MAIN.0) / heard as f32 - 6.0).min(72.0);
    let hits = &mut face.hits;
    hits.patch = m.r(LX, LY, LW, 266.0);
    let mut nums: Vec<Num> = Vec::new();
    with_brush(ui.painter(), |b| {
        b.rrect(
            out_bar,
            2.0 * k,
            Fill::Solid(mix(p.lcd_lo, p.lcd_ink, 0.78)),
        );
        let word = t("face.modulus.out");
        super::cond(11.0, p.out_ink, 0.1, true).put(
            b,
            s,
            m,
            (44.0, OUT_Y + 11.0),
            80.0,
            Align2::LEFT_CENTER,
            Src::Str(&word),
        );
        // Into OUT: each carrier's level on its wire (without its unit where the carriers
        // stand too close for the board's 72-point box; the help line says it).
        for o in 0..OPS {
            if !tp.carrier(o) || pl.spare[o] {
                continue;
            }
            let c = pos[o];
            let top = c.y + rr + 7.0 * k;
            b.segment(
                pos2(c.x, top),
                pos2(c.x, out_bar.top() - 7.0 * k),
                2.4 * k,
                p.lcd_ink,
                false,
            );
            arrow(b, k, pos2(c.x, out_bar.top()), vec2(0.0, 1.0), p.lcd_ink);
            let text = if out_w >= 62.0 {
                format!("{:+.1}\u{a0}dB", tp.out[o])
            } else {
                format!("{:+.1}", tp.out[o])
            };
            nums.push(Num {
                key: OP_KEYS[o].out,
                at: pos2(c.x, c.y + rr + 21.5 * k),
                text: super::minus(&text),
                edge: None,
                beside: false,
            });
        }
        // The wires, each with its index.
        for a in 0..OPS {
            for z in 0..OPS {
                let v = tp.m[a][z];
                if v == 0.0 || pl.spare[a] || pl.spare[z] {
                    continue;
                }
                let at = if a == z {
                    // Feedback: a loop on the operator's shoulder, its number beside it.
                    let c = pos[a] + vec2(rr * 0.95, -rr * 0.95);
                    b.circle_stroke(c, rr * 0.45, 2.4 * k, p.lcd_ink);
                    c + vec2(rr * 0.45 + 31.0 * k, 0.0)
                } else {
                    let (_, _, mid) = wire(b, k, p.lcd_ink, (pos[a], pos[z]), rr, a == sel, a < z);
                    mid
                };
                let straight = (pos[a].x - pos[z].x).abs() < 0.5 && a > z;
                // Where the rings stand too close for the number on its wire (three rows or
                // more), it stands beside the wire, the wire and its arrow seen whole.
                let gap = (pos[z].y - pos[a].y) / k - 2.0 * pl.r;
                let at = if straight && !pl.inline && gap < 44.0 {
                    pos2(at.x + 31.0 * k, at.y)
                } else {
                    at
                };
                nums.push(Num {
                    key: matrix_key(a, z),
                    at,
                    text: format!("{v:.2}"),
                    edge: Some((a, z)),
                    beside: pl.inline && straight,
                });
            }
        }
        if let (Some(from), Some(q)) = (face.wiring, ui.input(|i| i.pointer.interact_pos())) {
            b.segment(pos[from], q, 1.5 * k, p.lcd_dim, true);
        }
    });
    // The rings and the shelf.
    let any_spare = !pl.spares.is_empty();
    with_brush(ui.painter(), |b| {
        if any_spare {
            let wd = sans(11.5, p.lcd_dim, false);
            let word = t("face.modulus.spare");
            put(
                b,
                s,
                m,
                wd,
                (518.0, 96.0),
                60.0,
                Align2::CENTER_CENTER,
                &word,
            );
        }
        for o in 0..OPS {
            let amp = if live.sounding && !pl.spare[o] {
                live.tele[tel::AMP + o].clamp(0.0, 1.0)
            } else {
                0.0
            };
            if amp > 0.0 {
                hits.arcs.push((o, amp));
            }
            let ratio = freq_text(spec, o);
            ring(
                &ctx,
                b,
                s,
                m,
                p,
                (pos[o], radius(o)),
                (NAMES[o], &ratio),
                (
                    tp.carrier(o),
                    sel == o && !pl.spare[o],
                    pl.spare[o],
                    !tp.on[o],
                ),
                amp,
                left_free(&pl, o),
            );
            hits.rings.push((o, pos[o], radius(o), pl.spare[o]));
        }
        // «selected» left of the operator ringed twice, where the row leaves it room.
        if !pl.spare[sel] && pl.r / 32.0 >= INSIDE {
            let word = t("face.modulus.selected");
            let wd = sans(11.5, p.lcd_ink, false);
            let w = tw(&ctx, s, m, &wd, Src::Str(&word));
            let (x, y) = pl.at[sel];
            let right = x - pl.r - 18.0;
            let clear = (0..OPS).all(|o| {
                o == sel
                    || pl.spare[o]
                    || (pl.at[o].1 - y).abs() > pl.r * 2.0
                    || pl.at[o].0 + pl.r < right - w - 8.0
                    || pl.at[o].0 > x
            });
            if right - w >= 28.0 && clear {
                put(
                    b,
                    s,
                    m,
                    wd,
                    (right, y + 4.0),
                    w + 4.0,
                    Align2::RIGHT_CENTER,
                    &word,
                );
            }
        }
        // The arcs' key, while they are drawn.
        if !hits.arcs.is_empty() {
            let word = t("face.modulus.loudness");
            let wd = sans(11.5, p.lcd_ink, false);
            let w = tw(&ctx, s, m, &wd, Src::Str(&word));
            let (kx, ky) = if pl.spares.len() <= 4 {
                (546.0 - w, 277.0)
            } else {
                (546.0 - w, OUT_Y + 11.0)
            };
            b.arc(
                m.p(kx - 13.0, ky - 4.0),
                m.s(6.0),
                -FRAC_PI_2,
                std::f32::consts::PI * 0.7,
                3.4 * k,
                p.lcd_blue,
                false,
            );
            put(b, s, m, wd, (kx, ky), w + 4.0, Align2::LEFT_CENTER, &word);
        }
    });
    // The numbers: dragged; an edge's double-clicked away.
    for n in nums {
        let framed = connections(spec).any(|c| c.on && c.dst == n.key);
        let w = match n.edge {
            Some(_) => 50.0,
            None => out_w,
        };
        let r = Rect::from_center_size(n.at, vec2(w, 20.0) * k);
        let (range, per_px) = match n.edge {
            Some((a, z)) if a == z => ((0.0, 4.0), 0.02),
            Some(_) => ((-16.0, 16.0), 0.02),
            None => ((OUT_OFF, 6.0), 0.1),
        };
        let resp = drag_num(app, ui, track, spec, n.key, r, range, per_px, k);
        let st = State::of(&resp, resp.dragged());
        with_brush(ui.painter(), |b| {
            pill(b, s, m, p, r, &n.text, (framed, 13.0), st)
        });
        let src = framed.then(|| source_of(spec, n.key)).flatten();
        if framed {
            hits.framed.push(n.key.to_string());
        }
        if n.beside {
            let x = (r.right() - m.p(0.0, 0.0).x) / k + 10.0;
            let y = (n.at.y - m.p(0.0, 0.0).y) / k;
            with_brush(ui.painter(), |b| {
                let index = t("face.modulus.index");
                if let Some(name) = &src {
                    put(
                        b,
                        s,
                        m,
                        sans(11.5, p.lcd_dim, false),
                        (x, y - 3.0),
                        90.0,
                        Align2::LEFT_CENTER,
                        &index,
                    );
                    let by = tf("face.modulus.by", &[("src", name)]);
                    put(
                        b,
                        s,
                        m,
                        sans(11.5, p.lcd_violet_w, true),
                        (x, y + 11.0),
                        90.0,
                        Align2::LEFT_CENTER,
                        &by,
                    );
                } else {
                    put(
                        b,
                        s,
                        m,
                        sans(11.5, p.lcd_dim, false),
                        (x, y + 4.0),
                        90.0,
                        Align2::LEFT_CENTER,
                        &index,
                    );
                }
            });
        }
        if let Some((a, z)) = n.edge {
            if resp.double_clicked() {
                crate::views::inst::fm::disconnect(app, track, spec, a, z);
            }
            if resp.hovered() || resp.dragged() {
                let mut tip = tf(
                    if a < z {
                        "fm.edge.back_tip"
                    } else {
                        "fm.edge.tip"
                    },
                    &[
                        ("from", &NAMES[a]),
                        ("to", &NAMES[z]),
                        ("v", &format!("{:.2}", tp.m[a][z])),
                    ],
                );
                if let Some(name) = &src {
                    tip = format!("{tip} \u{b7} {}", tf("face.modulus.by", &[("src", name)]));
                }
                hint::set_text(&ctx, &tip, "", Caps::PARAM);
            }
        } else if resp.hovered() || resp.dragged() {
            let name = spec
                .kind
                .param(n.key)
                .map_or(String::new(), |i| t(i.label_key));
            hint::set_text(&ctx, &name, &n.text, Caps::PARAM);
        }
        hits.note(n.key, r);
        hits.read(n.key, n.text.clone());
    }
    hits.note("out", out_bar);
    rings_act(app, ui, s, face, track, spec, &tp, &pos, &radius, out_bar);
}

/// The rings' gestures (the classic graph's): a click selects, a drag wires (onto another
/// ring: it modulates it; onto itself: feedback; onto OUT: heard), a right-click opens the
/// operator's menu (heard or not, muted or not).
#[allow(clippy::too_many_arguments)]
fn rings_act(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    face: &mut Face,
    track: TrackId,
    spec: &NativeSpec,
    tp: &Topo,
    pos: &[Pos2; OPS],
    radius: &dyn Fn(usize) -> f32,
    out_bar: Rect,
) {
    use crate::views::inst::fm::{connect, set_carrier};
    let pointer = ui.input(|i| i.pointer.interact_pos());
    for o in 0..OPS {
        let rr = radius(o);
        let node = Rect::from_center_size(pos[o], Vec2::splat(rr * 2.0));
        let resp = ui.interact(
            node,
            egui::Id::new(("modulus-algo-op", track.0, o)),
            Sense::click_and_drag(),
        );
        resp.widget_info(|| {
            egui::WidgetInfo::labeled(
                egui::WidgetType::Button,
                true,
                tf("fm.node.tip", &[("op", &NAMES[o])]),
            )
        });
        if resp.hovered() {
            hint::set_text(
                ui.ctx(),
                &tf("fm.node.tip", &[("op", &NAMES[o])]),
                &freq_text(spec, o),
                Caps {
                    menu: true,
                    ..Caps::NONE
                },
            );
        }
        if resp.clicked() {
            app.inst.fm.selected = o;
        }
        if resp.drag_started() {
            face.wiring = Some(o);
        }
        if resp.drag_stopped() {
            if let (Some(from), Some(q)) = (face.wiring.take(), pointer) {
                if let Some(to) = (0..OPS).find(|x| pos[*x].distance(q) <= radius(*x) * 1.2) {
                    connect(app, track, spec, from, to);
                } else if out_bar.contains(q) {
                    set_carrier(app, track, spec, from, true);
                }
            }
        }
        let menu_id = egui::Id::new(("modulus-algo-op-menu", track.0, o));
        if resp.secondary_clicked() {
            parts::toggle_popup(ui, menu_id);
        }
        let items = [
            Item::action(Src::Key(if tp.carrier(o) {
                "fm.node.unhear"
            } else {
                "fm.node.hear"
            })),
            Item::action(Src::Key(if tp.on[o] {
                "fm.node.mute"
            } else {
                "fm.node.unmute"
            })),
        ];
        match parts::popup(ui, menu_id, node, s, &items) {
            Some(0) => set_carrier(app, track, spec, o, !tp.carrier(o)),
            Some(1) => app.set_inst_value(
                track,
                OP_KEYS[o].on,
                if tp.on[o] { 0.0 } else { 1.0 },
                false,
            ),
            _ => {}
        }
        face.hits
            .note(format!("op.{}", NAMES[o].to_lowercase()), node);
    }
    if face.wiring.is_some() && !ui.input(|i| i.pointer.primary_down()) {
        face.wiring = None;
    }
}

/// The matrix grid on the board: its first cell's corner, a cell's pitch.
const GX: f32 = 78.0;
const GY: f32 = 108.0;
const CW: f32 = 51.0;
const CH: f32 = 25.0;

/// The matrix in the graph's place (Grid, the board's `grid`): from the row's operator to the
/// column's, the same wires as numbers — an index into an operator, a level into OUT; each
/// cell dragged, double-clicked clear, a source dropped on it; who moves the framed ones said
/// under it.
#[allow(clippy::too_many_arguments)]
fn grid(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &ModulusInk,
    face: &mut Face,
    track: TrackId,
    spec: &NativeSpec,
) {
    let ctx = ui.ctx().clone();
    let k = m.k;
    let tp = Topo::of(spec);
    let hits = &mut face.hits;
    hits.patch = m.r(LX, LY, LW, 266.0);
    let out_word = t("face.modulus.out");
    // The key over the rows' letters, whole up to the first column's (at 200 % its 60 points
    // cut it: «from ↓ t…»).
    let key_word = t("face.modulus.grid_from");
    let key_room = GX + 0.5 * CW - 1.0 - 6.0 - (LX + 16.0);
    let key_words = super::fitted_to(
        &ui.ctx().clone(),
        s,
        m,
        sans(11.0, p.lcd_dim, false),
        Src::Str(&key_word),
        key_room,
        0.85,
    );
    with_brush(ui.painter(), |b| {
        put(
            b,
            s,
            m,
            key_words,
            (LX + 16.0, GY - 8.0),
            key_room + 2.0,
            Align2::LEFT_BOTTOM,
            &key_word,
        );
        for c in 0..=OPS {
            let (word, lit) = match NAMES.get(c) {
                Some(name) => (name.to_string(), tp.used(c)),
                None => (out_word.clone(), true),
            };
            let ink = if lit { p.lcd_ink } else { p.lcd_dim };
            let x = GX + (c as f32 + 0.5) * CW + 4.0;
            super::cond(12.5, ink, 0.0, true).put(
                b,
                s,
                m,
                (x, GY - 8.0),
                CW,
                Align2::CENTER_BOTTOM,
                Src::Str(&word),
            );
        }
    });
    let mut said: Vec<String> = Vec::new();
    for r in 0..OPS {
        let row = m.r(LX + 26.0, GY + r as f32 * CH, 24.0, CH - 4.0);
        let rresp = ui.interact(
            row,
            egui::Id::new(("modulus-algo-row", track.0, r)),
            Sense::click(),
        );
        if rresp.clicked() {
            app.inst.fm.selected = r;
        }
        let ink = if tp.used(r) { p.lcd_ink } else { p.lcd_dim };
        with_brush(ui.painter(), |b| {
            let y = GY + (r as f32 + 0.5) * CH + 4.5;
            let wd = super::cond(13.0, ink, 0.0, false);
            wd.put(
                b,
                s,
                m,
                (LX + 38.0, y),
                24.0,
                Align2::CENTER_BOTTOM,
                Src::Str(NAMES[r]),
            );
        });
        for c in 0..=OPS {
            // The column's operator, or OUT past them.
            let to = NAMES.get(c).copied().unwrap_or_default();
            let cell = m.r(
                GX + c as f32 * CW + 5.0,
                GY + r as f32 * CH,
                CW - 4.0,
                CH - 4.0,
            );
            let (key, range, per_px, v, on) = if c < OPS {
                let key = matrix_key(r, c);
                let v = spec.get(key);
                let range = if r == c { (0.0, 4.0) } else { (-16.0, 16.0) };
                (key, range, 0.02, v, v != 0.0)
            } else {
                let key = OP_KEYS[r].out;
                let v = spec.get(key);
                (key, (OUT_OFF, 6.0), 0.1, v, v > OUT_OFF)
            };
            let text = if !on {
                String::new()
            } else if c < OPS {
                if v.abs() >= 10.0 {
                    format!("{v:.1}")
                } else {
                    format!("{v:.2}")
                }
            } else {
                super::minus(&format!("{v:.1}"))
            };
            let resp = drag_num(app, ui, track, spec, key, cell, range, per_px, k);
            if resp.double_clicked() {
                let default = spec.kind.param(key).map(|i| i.default).unwrap_or(0.0);
                crate::views::inst::fm::batch(
                    app,
                    track,
                    spec,
                    "cmd.fm_disconnect",
                    &[(key, default)],
                );
            }
            let framed = connections(spec).any(|x| x.on && x.dst == key);
            if framed {
                let to = if c < OPS {
                    to.to_string()
                } else {
                    out_word.clone()
                };
                if let Some(name) = source_of(spec, key) {
                    said.push(tf(
                        "face.modulus.grid_by",
                        &[("from", &NAMES[r]), ("to", &to), ("src", &name)],
                    ));
                }
                hits.framed.push(key.to_string());
            }
            let hot = resp.hovered() || resp.dragged();
            with_brush(ui.painter(), |b| {
                let fill = if on {
                    mix(p.lcd, p.white, if hot { 0.5 } else { 0.35 })
                } else if hot {
                    mix(p.lcd_lo, p.lcd_ink, 0.14)
                } else {
                    mix(p.lcd_lo, p.lcd_ink, 0.06)
                };
                b.rrect(cell, 2.0 * k, Fill::Solid(fill));
                let (w, ink) = if framed {
                    (2.2, p.lcd_violet)
                } else if on {
                    (1.3, p.lcd_ink)
                } else {
                    (0.8, p.lcd_grid)
                };
                b.rrect_stroke(cell, 2.0 * k, w * k, ink);
                if on {
                    mono_bold(12.5, p.lcd_ink).put_in(
                        b,
                        s,
                        m.tk,
                        cell,
                        egui::Align::Center,
                        Src::Str(&text),
                    );
                }
                if resp.has_focus() {
                    crate::kit::focus_ring(b, cell, 2.0 * k, s);
                }
            });
            if hot {
                let tip = if c < OPS && r == c {
                    tf("fm.cell.fb", &[("op", &NAMES[r])])
                } else if c < OPS {
                    tf("fm.cell.index", &[("from", &NAMES[r]), ("to", &to)])
                } else {
                    tf("fm.cell.out", &[("op", &NAMES[r])])
                };
                hint::set_text(&ctx, &tip, &text, Caps::PARAM);
            }
            hits.note(key, cell);
            if on {
                hits.read(key, text);
            }
        }
    }
    if !said.is_empty() {
        let ky = GY + OPS as f32 * CH + 14.0;
        let text = said.join(", ");
        with_brush(ui.painter(), |b| {
            b.rrect(
                m.r(GX + 5.0, ky - 10.0, 18.0, 12.0),
                2.0 * k,
                Fill::Solid(mix(p.lcd, p.white, 0.35)),
            );
            b.rrect_stroke(
                m.r(GX + 5.0, ky - 10.0, 18.0, 12.0),
                2.0 * k,
                2.2 * k,
                p.lcd_violet,
            );
            let wd = super::fitted(
                &ctx,
                s,
                m,
                sans(11.5, p.lcd_violet_w, true),
                Src::Str(&text),
                LX + LW - 16.0 - (GX + 30.0),
            );
            put(
                b,
                s,
                m,
                wd,
                (GX + 30.0, ky),
                LX + LW - 16.0 - (GX + 30.0),
                Align2::LEFT_CENTER,
                &text,
            );
        });
    }
}

/// The plot of the partials (board): its top and bottom, its left edge's number column.
const PY0: f32 = LY + 293.0;
const PY1: f32 = LY + 404.0;
const PX0: f32 = LX + 46.0;
const PXW: f32 = LW - 62.0;

/// The rate the partials are worked out at while nothing sounds (the classic's).
const QUIET_RATE: f32 = 48_000.0;

/// The plot's figures: the plain mono at 11 (the board's 500).
fn axis(ink: Color32) -> crate::views::fx::board::Words {
    crate::views::fx::board::Words::new(11.0, ink).mono()
}

/// A level's height on the plot (board y), clamped to its floor.
fn sy(db: f32) -> f32 {
    PY0 + (PY1 - PY0) * (0.0 - db.clamp(law::FLOOR_DB, 0.0)) / -law::FLOOR_DB
}

/// The partials those wires make (the board's `spectrum`): at the strike — every envelope at
/// its peak, the indices whole — of the note sounding (or C4 at rest), worked out by the
/// voice itself and kept until the patch or the note changes; solid from the first carrier,
/// hollow from the second, one style when their stacks share a modulator. Carson's edge,
/// Nyquist, and the guard's verdict under it.
#[allow(clippy::too_many_arguments)]
fn spectrum(
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &ModulusInk,
    face: &mut Face,
    spec: &NativeSpec,
    live: &Live,
) {
    let ctx = ui.ctx().clone();
    let k = m.k;
    let key = if live.sounding {
        live.tele[tel::KEY].round().clamp(0.0, 127.0) as u8
    } else {
        60
    };
    let rate = if live.sounding && live.tele[tel::RATE] > 1000.0 {
        live.tele[tel::RATE]
    } else {
        QUIET_RATE
    };
    face.partials.ask(&ctx, spec, key, rate);
    let st = &face.partials.strike;
    let (bw, factor, tame) = if live.sounding {
        (
            live.tele[tel::BANDWIDTH],
            live.tele[tel::FACTOR],
            live.tele[tel::TAME],
        )
    } else {
        (st.bandwidth, st.factor, st.tame)
    };
    let nyq = rate * 0.5;
    let span = (nyq / law::F_LO).ln();
    let sx = |f: f32| PX0 + PXW * (f.max(law::F_LO) / law::F_LO).ln() / span;
    let hits = &mut face.hits;
    hits.plot = m.r(PX0, PY0, PXW, PY1 - PY0);
    with_brush(ui.painter(), |b| {
        let y = LY + 266.0;
        b.dashed(
            &[m.p(LX + 14.0, y), m.p(LX + LW - 14.0, y)],
            k,
            with_alpha(p.lcd_dim, 0.55),
            2.0 * k,
            4.0 * k,
        );
        // The title and the stacks' keys.
        let ty = LY + 282.0;
        let title = tf(
            "face.modulus.strike",
            &[("note", &crate::note_names::name(key))],
        );
        let r = put(
            b,
            s,
            m,
            sans(12.0, p.lcd_ink, true),
            (LX + 16.0, ty),
            140.0,
            Align2::LEFT_CENTER,
            &title,
        );
        let mut kx = ((r.right() - m.p(0.0, 0.0).x) / k + 18.0).max(LX + 134.0);
        let keys: Vec<(String, bool)> = if st.apart {
            st.stacks
                .iter()
                .enumerate()
                .map(|(i, x)| {
                    let c = NAMES[x.carrier];
                    let word = if x.mods.is_empty() {
                        tf("face.modulus.alone", &[("c", &c)])
                    } else {
                        let ms: Vec<&str> = x.mods.iter().map(|o| NAMES[*o]).collect();
                        tf("face.modulus.from", &[("c", &c), ("m", &ms.join("+"))])
                    };
                    (word, i == 0)
                })
                .collect()
        } else if st.stacks.is_empty() {
            Vec::new()
        } else {
            vec![(t("face.modulus.all"), true)]
        };
        let mut legend_end = kx - 18.0;
        for (word, solid) in &keys {
            let swatch = m.r(kx, ty - 9.0, 5.0, 10.0);
            if *solid {
                b.rrect(swatch, 0.5 * k, Fill::Solid(p.lcd_ink));
            } else {
                b.rrect(swatch, 0.5 * k, Fill::Solid(mix(p.lcd, p.white, 0.35)));
                b.rrect_stroke(swatch, 0.5 * k, 1.3 * k, p.lcd_ink);
            }
            let wd = sans(11.5, p.lcd_ink, false);
            let x = kx + if *solid { 11.0 } else { 12.0 };
            let w = tw(&ctx, s, m, &wd, Src::Str(word));
            put(b, s, m, wd, (x, ty), w + 4.0, Align2::LEFT_CENTER, word);
            legend_end = x + w;
            kx = x + w + 22.0;
        }
        // The grid and its numbers.
        let right = sx(nyq);
        for db in [0.0f32, -24.0, -48.0, -72.0] {
            line(b, m, (PX0, sy(db)), (right, sy(db)), 0.9, p.lcd_grid);
            let lab = super::minus(&format!("{db:.0}"));
            put(
                b,
                s,
                m,
                axis(p.lcd_dim),
                (PX0 - 6.0, sy(db) + 4.0),
                30.0,
                Align2::RIGHT_CENTER,
                &lab,
            );
        }
        for f in [
            100.0f32, 200.0, 500.0, 1000.0, 2000.0, 5000.0, 10000.0, 20000.0,
        ] {
            if f >= nyq {
                continue;
            }
            line(b, m, (sx(f), PY0), (sx(f), PY1), 0.8, p.lcd_grid);
            let lab = if f >= 1000.0 {
                format!("{:.0}k", f / 1000.0)
            } else {
                format!("{f:.0}")
            };
            put(
                b,
                s,
                m,
                axis(p.lcd_dim),
                (sx(f), PY1 + 15.0),
                40.0,
                Align2::CENTER_CENTER,
                &lab,
            );
        }
        put(
            b,
            s,
            m,
            sans(11.0, p.lcd_dim, false),
            // Beside the levels' column, not under its «−72» (a line apart they touched at
            // 150 %), still left of the first frequency.
            (PX0 - 4.0, PY1 + 15.0),
            30.0,
            Align2::LEFT_CENTER,
            "Hz",
        );
        // Nyquist, the plot's right edge, and Carson's edge left of it.
        line(b, m, (right, PY0), (right, PY1), 1.4, p.lcd_dim);
        let nyq_word = t("fm.nyquist");
        let nw = tw(
            &ctx,
            s,
            m,
            &sans(11.5, p.lcd_dim, false),
            Src::Str(&nyq_word),
        );
        put(
            b,
            s,
            m,
            sans(11.5, p.lcd_dim, false),
            (right + 2.0, ty),
            nw + 4.0,
            Align2::RIGHT_CENTER,
            &nyq_word,
        );
        if bw > 0.0 {
            let cx = sx(bw).min(right);
            if bw < nyq {
                b.dashed(
                    &[m.p(cx, PY0), m.p(cx, PY1)],
                    1.4 * k,
                    p.lcd_ink,
                    4.0 * k,
                    3.0 * k,
                );
            }
            let mut hz = String::new();
            crate::views::inst::write_readout(bw, "Hz", &mut hz);
            let word = super::nb(&tf("fm.carson", &[("hz", &hz)]));
            let wd = sans(11.5, p.lcd_ink, false);
            let w = tw(&ctx, s, m, &wd, Src::Str(&word));
            let end = (cx + 4.0)
                .min(right + 2.0 - nw - 12.0)
                .max(legend_end + 14.0 + w);
            if end <= right + 2.0 - nw - 10.0 {
                put(b, s, m, wd, (end, ty), w + 4.0, Align2::RIGHT_CENTER, &word);
            }
        }
    });
    // The partials.
    with_brush(ui.painter(), |b| {
        let two = st.apart && st.stacks.len() == 2;
        for (i, stack) in st.stacks.iter().enumerate() {
            let dx = if two {
                if i == 0 {
                    -3.4
                } else {
                    3.4
                }
            } else {
                0.0
            };
            let solid = i == 0 || !st.apart;
            for &(f, db) in &stack.partials {
                let (x, y) = (sx(f) + dx, sy(db));
                if PY1 - y < 1.0 {
                    continue;
                }
                let bar = m.r(x - 2.6, y, 5.2, PY1 - y);
                if solid {
                    b.rrect(bar, 0.6 * k, Fill::Solid(p.lcd_ink));
                } else {
                    b.rrect(bar, 0.6 * k, Fill::Solid(mix(p.lcd, p.white, 0.35)));
                    b.rrect_stroke(bar, 0.6 * k, 1.3 * k, p.lcd_ink);
                }
                hits.bars.push((i, f, db));
            }
        }
    });
    // The voice's rate, the quality, the guard, and what the guard sees.
    let folds = bw > 0.45 * rate;
    let q = spec.get("quality").round() as usize;
    let g = spec.get("guard").round() as usize;
    let verdict = if tame < 0.999 {
        tf(
            "fm.guard.tamed",
            &[("pct", &format!("{:.0}", tame * 100.0))],
        )
    } else if folds && factor <= 1.0 {
        t("fm.guard.folds")
    } else {
        t("fm.guard.clean")
    };
    let warn = tame < 0.999 || (folds && factor <= 1.0);
    let status = format!(
        "{} \u{00d7}{:.0} \u{b7} {} \u{b7} {} \u{b7} {verdict}",
        t("fm.sound.rate"),
        factor.max(1.0),
        t(QUALITIES[q.min(QUALITIES.len() - 1)]),
        t(GUARDS[g.min(GUARDS.len() - 1)])
    );
    let plot = hits.plot;
    hits.read("status", status.clone());
    with_brush(ui.painter(), |b| {
        let ink = if warn { p.lcd_ink } else { p.lcd_dim };
        let wd = super::fitted(
            &ctx,
            s,
            m,
            sans(11.5, ink, warn),
            Src::Str(&status),
            LW - 32.0,
        );
        put(
            b,
            s,
            m,
            wd,
            (LX + 16.0, LY + LH - 9.0),
            LW - 32.0,
            Align2::LEFT_CENTER,
            &status,
        );
    });
    let resp = ui.interact(plot, egui::Id::new("modulus-algo-plot"), Sense::hover());
    parts::display_hint(
        ui,
        &resp,
        "face.modulus.partials",
        &t("face.modulus.partials_tip"),
    );
}

/// The screen: the patch (or the matrix) over its partials.
#[allow(clippy::too_many_arguments)]
pub(super) fn screen(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &ModulusInk,
    face: &mut Face,
    track: TrackId,
    spec: &NativeSpec,
    live: &Live,
) {
    let glass = with_brush(ui.painter(), |b| lcd(b, m, p, (LX, LY, LW, LH), 5.0));
    face.hits.lcd = glass;
    if app.inst.fm.matrix_view {
        grid(app, ui, s, m, p, face, track, spec);
    } else {
        graph(app, ui, s, m, p, face, track, spec, live);
    }
    spectrum(ui, s, m, p, face, spec, live);
}

/// The morph square on the board: its glass, the travel's inset, a corner key's offset.
const PAD: (f32, f32, f32) = (592.0, 317.0, 200.0);
const INSET: f32 = 32.0;
const KEY_OFF: f32 = 20.0;

/// The morph square (the board's `morph`): a small liquid crystal, the puck's travel ruled in
/// quarters, the four corner keys outside it (a click stores the operators and the matrix
/// there, a right-click forgets them), the puck dragged between them; until a corner is
/// stored, what to do in two lines.
#[allow(clippy::too_many_arguments)]
pub(super) fn pad(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &ModulusInk,
    hits: &mut Hits,
    track: TrackId,
    spec: &NativeSpec,
) {
    use cantus_core::inst::fm::{morph_snapshot, MORPH_CORNERS};
    let k = m.k;
    let (x, y, w) = PAD;
    let glass = with_brush(ui.painter(), |b| lcd(b, m, p, (x, y, w, w), 5.0));
    hits.pad = glass;
    let (gx0, gy0, gx1, gy1) = (x + INSET, y + INSET, x + w - INSET, y + w - INSET);
    let travel = m.r(gx0, gy0, gx1 - gx0, gy1 - gy0);
    let resp = ui.interact(
        travel.expand(9.0 * k),
        egui::Id::new(("modulus-algo-pad", track.0)),
        Sense::click_and_drag(),
    );
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Slider, true, t("fm.morph")));
    if resp.dragged() || resp.clicked() {
        if let Some(q) = resp.interact_pointer_pos() {
            let nx = ((q.x - travel.left()) / travel.width()).clamp(0.0, 1.0);
            let ny = ((travel.bottom() - q.y) / travel.height()).clamp(0.0, 1.0);
            crate::views::inst::fm::drag_values(app, track, &[("morph.x", nx), ("morph.y", ny)]);
        }
    }
    if resp.drag_stopped() || resp.clicked() {
        app.end_gesture();
    }
    parts::display_hint(ui, &resp, "fm.morph.tip", "");
    hits.note("pad", travel);
    // The corners: 1 bottom-left, 2 bottom-right, 3 top-left, 4 top-right (the classic's).
    let corners = [
        (gx0, gy1, -1.0, 1.0),
        (gx1, gy1, 1.0, 1.0),
        (gx0, gy0, -1.0, -1.0),
        (gx1, gy0, 1.0, -1.0),
    ];
    let mut keys = [(Rect::NOTHING, false, false); 4];
    for (i, (cx, cy, ox, oy)) in corners.iter().enumerate() {
        let r = m.r(cx + ox * KEY_OFF - 9.0, cy + oy * KEY_OFF - 9.0, 18.0, 18.0);
        let stored = spec.text(MORPH_CORNERS[i]).is_some();
        let n = (i + 1).to_string();
        let tip = tf("fm.morph.corner_tip", &[("n", &n)]);
        let cresp = ui.interact(
            r.expand(2.0 * k),
            egui::Id::new(("modulus-algo-corner", track.0, i)),
            Sense::click(),
        );
        cresp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &tip));
        if cresp.clicked() {
            app.set_inst_text(track, MORPH_CORNERS[i], Some(morph_snapshot(spec)));
        }
        if cresp.secondary_clicked() && stored {
            app.set_inst_text(track, MORPH_CORNERS[i], None);
        }
        if cresp.hovered() {
            hint::set_text(ui.ctx(), &tip, "", Caps::NONE);
        }
        hits.note(format!("corner.{n}"), r);
        keys[i] = (r, stored, cresp.hovered());
    }
    let any = keys.iter().any(|q| q.1);
    let (mx, my) = (
        spec.get("morph.x").clamp(0.0, 1.0),
        spec.get("morph.y").clamp(0.0, 1.0),
    );
    with_brush(ui.painter(), |b| {
        for i in 0..=4 {
            let a = i as f32 / 4.0;
            line(
                b,
                m,
                (gx0 + (gx1 - gx0) * a, gy0),
                (gx0 + (gx1 - gx0) * a, gy1),
                0.9,
                p.lcd_grid,
            );
            line(
                b,
                m,
                (gx0, gy0 + (gy1 - gy0) * a),
                (gx1, gy0 + (gy1 - gy0) * a),
                0.9,
                p.lcd_grid,
            );
        }
        for (i, (r, stored, hot)) in keys.iter().enumerate() {
            let fill = if *stored {
                p.lcd_ink
            } else if *hot {
                mix(p.lcd, p.white, 0.4)
            } else {
                mix(p.lcd, p.white, 0.18)
            };
            b.rrect(*r, 3.0 * k, Fill::Solid(fill));
            b.rrect_stroke(*r, 3.0 * k, 1.4 * k, p.lcd_ink);
            let ink = if *stored { p.lcd } else { p.lcd_ink };
            mono_bold(12.0, ink).put_in(
                b,
                s,
                m.tk,
                *r,
                egui::Align::Center,
                Src::Str(&(i + 1).to_string()),
            );
        }
        if !any {
            let wd = sans(12.5, p.lcd_ink, true);
            put(
                b,
                s,
                m,
                wd,
                (x + w / 2.0, y + w / 2.0 - 6.0),
                w - 24.0,
                Align2::CENTER_CENTER,
                &t("face.modulus.empty1"),
            );
            put(
                b,
                s,
                m,
                wd,
                (x + w / 2.0, y + w / 2.0 + 10.0),
                w - 24.0,
                Align2::CENTER_CENTER,
                &t("face.modulus.empty2"),
            );
        }
        let c = m.p(gx0 + (gx1 - gx0) * mx, gy1 - (gy1 - gy0) * my);
        b.circle_stroke(c, 11.0 * k, 1.8 * k, p.lcd_ink);
        b.circle(c, 5.5 * k, Fill::Solid(p.lcd_ink));
        if resp.has_focus() {
            crate::kit::focus_ring(b, travel, 3.0 * k, s);
        }
    });
    hits.read("morph.x", format!("{:.0}", mx * 100.0));
    hits.read("morph.y", format!("{:.0}", my * 100.0));
}
