//! Fides's plan (a child of `fides::plan`): the board's hero, the instrument on plan paper.
//! The chosen resonator drawn large as an elevation (the marimba's undercut bar on its node
//! cords, a string between its bridge and nut, a tine from its clamp …) with its first
//! mode faint along it; B under A when it is on; the exciter at its strike point as a
//! handle with its dimension line (`exc.pos`, from the left end), the microphone at its own
//! (`a.listen`, from the right end: ½ reads the same from either), each with its value in a
//! small paper well — the kit's cell, every gesture of a knob. Under it the partials on one
//! log axis, mirrored: up, how loud each is struck and heard — outlined what the strike
//! point and the mic allow (`fides::ladder`, the DSP's mode shapes), filled what the
//! contact lets through (a smooth pulse's envelope `1/(1 + 0.7u²)`, `u = 2fτ`), its
//! spectrum dashed; down, how long each rings (`T60 = decay · 2^(−key decay · (key − 60)/12)
//! · ratio^−p`, `p = fides_voice::material_p`). Everything is computed from the settings;
//! nothing here moves on its own (ADR 0192).

use super::{mono, nb, number, sans, tw, Hits, Look, Now};
use crate::app::CantusApp;
use crate::i18n::{t, tf};
use crate::kit::color::{mix, with_alpha};
use crate::kit::skin::boards::FidesInk;
use crate::kit::text::Src;
use crate::kit::{with_brush, Brush, Fill, Style};
use crate::views::fx::board::Map;
use cantus_core::{NativeSpec, TrackId};
use cantus_dsp::fides::exciter::ExciterKind;
use cantus_dsp::fides::tables::{partials, shape, Partial, ResKind, MAX_MODES};
use cantus_dsp::fides::FidesSettings;
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect, Sense};

/// The paper sheet, on the board.
pub const PAPER: (f32, f32, f32, f32) = (12.0, 34.0, 560.0, 346.0);
/// The resonator: its ends, its top and its thickness.
const BX0: f32 = 66.0;
const BX1: f32 = 506.0;
const BY: f32 = 106.0;
const BH: f32 = 22.0;
/// The ladder: the x of ×0.8 and of ×64, the mirror's axis.
const LX0: f32 = 92.0;
const LX1: f32 = 546.0;
const LAX: f32 = 284.0;
/// The upper lane's 0 dB and its floor.
const UP_TOP: f32 = 218.0;
const DB_LO: f32 = -54.0;
/// The lower lane's room under the mirror, and the board's points per decade of T60.
const DN_ROOM: f32 = 36.0;
const DN_PX: f32 = 14.0;

fn bar_x(u: f32) -> f32 {
    BX0 + (BX1 - BX0) * u
}

/// A ratio's x on the ladder whose left end is the ratio `lo` (×0.8, or under the lowest
/// partial: a bell's hum sits at ×0.5).
fn lad_x(r: f32, lo: f32) -> f32 {
    LX0 + (r.max(lo).ln() - lo.ln()) / (64f32.ln() - lo.ln()) * (LX1 - LX0)
}

fn db(v: f32) -> f32 {
    20.0 * v.max(1e-9).log10()
}

fn db_y(v: f32) -> f32 {
    LAX - (v.min(3.0) - DB_LO) / (0.0 - DB_LO) * (LAX - UP_TOP)
}

/// The contact's spectrum at `f` Hz for a pulse `ms` long, 1 at DC.
pub fn contact(f: f32, ms: f32) -> f32 {
    let u = 2.0 * f * ms * 1e-3;
    1.0 / (1.0 + 0.7 * u * u)
}

/// Whether the exciter lands as a pulse (its contact shapes the spectrum).
fn impulsive(k: ExciterKind) -> bool {
    matches!(
        k,
        ExciterKind::Pluck | ExciterKind::Pick | ExciterKind::Mallet
    )
}

/// One partial as the ladder draws it.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct Rung {
    pub ratio: f32,
    /// What the strike point and the mic allow, dB from the fundamental.
    pub allow: f32,
    /// What is heard once the contact has filtered it, dB.
    pub heard: f32,
    /// How long it rings, seconds.
    pub t60: f32,
}

/// The rungs for these settings at `now`'s key (the newest note, or C4): their count.
pub fn rungs(fs: &FidesSettings, now: &Now, out: &mut [Rung; 24]) -> usize {
    let mut raw = [(0f32, 0f32); 24];
    let n = super::super::ladder(fs, &mut raw);
    let w0 = raw.first().map_or(0.0, |r| r.1);
    let peak = raw[..n].iter().fold(0f32, |m, r| m.max(r.1));
    let base = if w0 > 1e-6 { w0 } else { peak.max(1e-9) };
    let p = cantus_dsp::fides::voice::material_p(fs.a.material) as f32;
    let key_t = (-fs.a.decay_key * (now.key as f32 - 60.0) / 12.0).exp2();
    let ref_c = contact(now.f0, fs.exc.contact_ms);
    let pulse = impulsive(fs.exc.kind);
    for (o, (ratio, w)) in out.iter_mut().zip(&raw[..n]) {
        let allow = db(*w / base);
        let heard = if pulse {
            allow + db(contact(ratio * now.f0, fs.exc.contact_ms) / ref_c)
        } else {
            allow
        };
        *o = Rung {
            ratio: *ratio,
            allow,
            heard,
            t60: fs.a.decay_s * key_t * ratio.max(1e-3).powf(-p),
        };
    }
    n
}

/// The resonator's first mode along its length (0 … 1 from the left end), −1 … 1.
fn mode0(kind: ResKind, u: f32) -> f32 {
    if kind.is_guide() {
        return (std::f32::consts::PI * u).sin();
    }
    let mut table = [Partial {
        ratio: 0.0,
        m: 0,
        n: 0,
    }; MAX_MODES];
    if partials(kind, &mut table) == 0 {
        return 0.0;
    }
    shape(kind, &table[0], u.min(1.0 - u) as f64) as f32
}

/// The resonator's words: its kind's name (B's tube or pipe says how its end is).
fn res_name(kind: ResKind, b: bool) -> String {
    let i = kind as usize;
    match (b, kind) {
        (true, ResKind::Tube) => t("face.fides.tube_closed"),
        (true, ResKind::Pipe) => t("face.fides.pipe_open"),
        _ => t(super::RES_KEYS[i.min(11)]),
    }
}

/// The plan's paper: its shadow, its sheet and the blue grid, the bench lamp's pool at night.
fn paper(b: &mut Brush, m: &Map, p: &FidesInk, night: f32) {
    let (x0, y0, x1, y1) = PAPER;
    let k = m.k;
    let r = m.r(x0, y0, x1 - x0, y1 - y0);
    b.rrect(
        r.translate(vec2(0.0, 2.0 * k)),
        4.0 * k,
        Fill::Solid(with_alpha(p.black, p.shade)),
    );
    b.rrect(r, 4.0 * k, Fill::Solid(p.paper));
    let mut x = x0 + 8.0;
    while x < x1 {
        let major = ((x - x0 - 8.0) as i32) % 60 == 0;
        let c = with_alpha(if major { p.p_grid2 } else { p.p_grid }, 0.5);
        b.vline(m.p(x, 0.0).x, r.top() + k, r.bottom() - k, 0.6 * k, c);
        x += 12.0;
    }
    let mut y = y0 + 8.0;
    while y < y1 {
        let major = ((y - y0 - 8.0) as i32) % 60 == 0;
        let c = with_alpha(if major { p.p_grid2 } else { p.p_grid }, 0.5);
        b.hline(r.left() + k, r.right() - k, m.p(0.0, y).y, 0.6 * k, c);
        y += 12.0;
    }
    if night > 0.01 {
        let c = m.p(x0 + (x1 - x0) * 0.42, y0 + (y1 - y0) * 0.38);
        let radii = vec2((x1 - x0) * 0.7, (y1 - y0) * 0.7) * k;
        b.radial(
            r,
            c,
            radii,
            &[
                (0.0, with_alpha(p.lamp, 0.38 * night)),
                (0.7, with_alpha(p.lamp, 0.08 * night)),
                (1.0, with_alpha(p.lamp, 0.0)),
            ],
            12,
        );
    }
    b.rrect_stroke(r, 4.0 * k, k, p.paper_edge);
}

/// A plan's dimension line from `x0` to `x1` at `y` in `ink`, arrows at both ends: where its
/// word and its well go (the well's rect on screen).
#[allow(clippy::too_many_arguments)]
fn dim_line(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    ctx: &egui::Context,
    (x0, x1, y): (f32, f32, f32),
    ink: Color32,
    label: &str,
    value: &str,
) -> Rect {
    let k = m.k;
    b.segment(m.p(x0, y), m.p(x1, y), k, ink, false);
    for (x, d) in [(x0, 1.0f32), (x1, -1.0)] {
        b.polygon(
            &[
                m.p(x + d * 6.0, y - 2.6),
                m.p(x, y),
                m.p(x + d * 6.0, y + 2.6),
            ],
            ink,
        );
    }
    let lw = tw(ctx, s, m, &sans(11.5, ink, true), Src::Str(label));
    let vw = tw(ctx, s, m, &mono(12.0, ink), Src::Str(&nb(value)));
    let (px0, _, px1, _) = PAPER;
    let mx = (x0 + x1) * 0.5;
    let x = (mx - (lw + 6.0 + vw) * 0.5)
        .max(px0 + 6.0)
        .min(px1 - 8.0 - (lw + 11.0 + vw));
    sans(11.5, ink, true).put(
        b,
        s,
        m,
        (x, y - 5.0),
        lw + 4.0,
        Align2::LEFT_CENTER,
        Src::Str(label),
    );
    m.r(x + lw + 2.0, y - 18.0, vw + 9.0, 15.0)
}

/// A paper well with its value (the board's 12-point mono on a white slip).
pub fn paper_well(b: &mut Brush, s: &Style, m: &Map, p: &FidesInk, r: Rect, text: &str) {
    let k = m.k;
    b.rrect(r, 2.5 * k, Fill::Solid(p.dim_well));
    b.rrect_stroke(r, 2.5 * k, 0.8 * k, p.p_dim);
    let text = nb(&super::minus(text));
    mono(12.0, p.p_ink).put_in(
        b,
        s,
        m.tk,
        r.translate(vec2(0.5 * k, 0.0)),
        egui::Align::Center,
        Src::Str(&text),
    );
}

/// The resonator's outline on the board: its top and its bottom at `u` (0 … 1 from the left
/// end), where it is solid.
fn outline(kind: ResKind, u: f32) -> Option<(f32, f32)> {
    let (top, bot, mid) = (BY, BY + BH, BY + BH * 0.5);
    Some(match kind {
        ResKind::String => return None,
        ResKind::Bar => (top, bot),
        ResKind::Marimba => {
            let (a, b) = (0.3, 0.7);
            if u > a && u < b {
                let t = (u - a) / (b - a);
                (top, bot - 32.0 * t * (1.0 - t))
            } else {
                (top, bot)
            }
        }
        ResKind::Tine => (mid - 3.0, mid + 3.0),
        ResKind::Plate => (mid - 5.0, mid + 5.0),
        ResKind::Membrane => (mid - 2.0, mid + 2.0),
        ResKind::Drumhead => (top, top + 3.0),
        ResKind::Tube | ResKind::Pipe => (top + 1.0, bot - 1.0),
        ResKind::Bell => {
            let h = 4.0 + 12.0 * (1.0 - u).powf(1.6);
            (mid - h, mid + h)
        }
        ResKind::Glass => {
            let h = if u < 0.62 {
                1.4 + 11.6 * (1.0 - (u / 0.62).powi(2)).max(0.0).sqrt()
            } else if u < 0.95 {
                1.4
            } else {
                12.0
            };
            (mid - h, mid + h)
        }
        ResKind::Pan => {
            let y = top + 2.0 + 12.0 * (std::f32::consts::PI * u).sin();
            (y, y + 3.0)
        }
    })
}

/// Whether the kind's strike and its mic are both measured from the left end (a tine's
/// tip, a bell's and a glass's lip): the others are symmetric, the mic from the right.
fn one_ended(kind: ResKind) -> bool {
    matches!(kind, ResKind::Tine | ResKind::Bell | ResKind::Glass)
}

/// The resonator drawn at A's place: its body in its material, its outline, what holds it.
fn elevation(b: &mut Brush, m: &Map, p: &FidesInk, fs: &FidesSettings) {
    let kind = fs.a.kind;
    let k = m.k;
    let wood =
        fs.a.material <= 0.5 && matches!(kind, ResKind::Bar | ResKind::Marimba | ResKind::Drumhead);
    let (hi, lo) = match kind {
        ResKind::Tube | ResKind::Pipe | ResKind::Glass => (p.tube1, p.tube2),
        _ if wood => (p.bar_hi, p.p_wood),
        _ => (p.metal0, p.metal1),
    };
    // Drumhead: the shell under its head.
    if kind == ResKind::Drumhead {
        let r = m.r(BX0 + 10.0, BY + 3.0, BX1 - BX0 - 20.0, BH + 2.0);
        b.rect(r, Fill::V(p.bar_hi, p.p_wood));
        b.rrect_stroke(r, 0.0, 1.0 * k, p.p_ink);
        for i in 0..6 {
            let x = BX0 + 18.0 + i as f32 * (BX1 - BX0 - 36.0) / 5.0;
            b.vline(m.p(x, 0.0).x, r.top(), r.bottom(), 0.8 * k, p.p_dim);
        }
    }
    if kind == ResKind::Pan {
        let r = m.r(BX0, BY, BX1 - BX0, BH + 6.0);
        b.rrect_stroke(r, 2.0 * k, 1.0 * k, p.p_dim);
    }
    // The body, in strips two points wide (its undercut and its flare are its own).
    let mut top = Vec::with_capacity(224);
    let mut bot = Vec::with_capacity(224);
    let steps = 220;
    for i in 0..=steps {
        let u = i as f32 / steps as f32;
        if let Some((y0, y1)) = outline(kind, u) {
            top.push(m.p(bar_x(u), y0));
            bot.push(m.p(bar_x(u), y1));
        }
    }
    for i in 1..top.len() {
        let r = Rect::from_min_max(
            pos2(top[i - 1].x, top[i - 1].y.min(top[i].y)),
            pos2(top[i].x + 0.3, bot[i - 1].y.max(bot[i].y)),
        );
        b.rect(r, Fill::V(hi, lo));
    }
    if wood && kind != ResKind::Drumhead {
        for i in 1..9 {
            let y = BY + 2.0 + i as f32 * 2.2;
            let dy = (i % 3) as f32 - 1.0;
            b.segment(
                m.p(BX0 + 4.0, y),
                m.p(BX1 - 4.0, y + dy * 0.6),
                0.5 * k,
                with_alpha(p.bar_grain, 0.5),
                false,
            );
        }
        // The undercut's grain shows the paper again.
        if kind == ResKind::Marimba {
            let under: Vec<Pos2> = bot.iter().map(|q| pos2(q.x, q.y)).collect();
            let foot: Vec<Pos2> = bot.iter().map(|q| pos2(q.x, m.p(0.0, BY + BH).y)).collect();
            b.between(&under, &foot, p.paper);
        }
    }
    if !top.is_empty() {
        let mut ring: Vec<Pos2> = top.clone();
        ring.extend(bot.iter().rev());
        ring.push(top[0]);
        b.polyline(&ring, 1.2 * k, p.p_ink);
    }
    let mid = BY + BH * 0.5;
    match kind {
        ResKind::String => {
            b.rect(
                m.r(BX0 - 3.0, BY - 1.0, 6.0, BH + 2.0),
                Fill::Solid(p.p_ink),
            );
            b.rect(
                m.r(BX1 - 2.0, BY + 3.0, 4.0, BH - 6.0),
                Fill::Solid(p.p_ink),
            );
            b.segment(m.p(BX0, mid), m.p(BX1, mid), 1.8 * k, p.p_copper, false);
            b.segment(
                m.p(BX0, mid - 0.6),
                m.p(BX1, mid - 0.6),
                0.5 * k,
                with_alpha(p.paper, 0.6),
                false,
            );
        }
        ResKind::Tine => {
            let r = m.r(BX1 - 34.0, BY - 6.0, 40.0, BH + 12.0);
            b.rrect(r, 2.0 * k, Fill::Solid(p.p_dim));
            b.rrect_stroke(r, 2.0 * k, k, p.p_ink);
        }
        ResKind::Membrane => {
            for x in [BX0 - 4.0, BX1 - 4.0] {
                b.rrect(m.r(x, mid - 8.0, 8.0, 16.0), 1.5 * k, Fill::Solid(p.p_dim));
            }
        }
        ResKind::Tube => {
            b.rrect(
                m.r(BX1 - 7.0, BY + 1.0, 7.0, BH - 2.0),
                1.5 * k,
                Fill::Solid(p.p_ink),
            );
        }
        ResKind::Pipe => {
            for x in [BX0, BX1] {
                b.segment(
                    m.p(x, BY + 1.0),
                    m.p(x, BY + BH - 1.0),
                    1.6 * k,
                    p.p_ink,
                    false,
                );
            }
        }
        ResKind::Pan => {
            for dx in [-0.18f32, 0.0, 0.18] {
                let u = 0.5 + dx;
                let y = BY + 2.0 + 12.0 * (std::f32::consts::PI * u).sin();
                b.segment(
                    m.p(bar_x(u) - 14.0, y - 1.0),
                    m.p(bar_x(u) + 14.0, y - 1.0),
                    0.9 * k,
                    p.p_dim,
                    true,
                );
            }
        }
        _ => {}
    }
}

/// The resonator's first mode along it (where it is defined: a tine's, a bell's and a
/// glass's from their free end to the middle), and the nodes it has inside.
fn mode_line(kind: ResKind) -> (Vec<(f32, f32)>, Vec<f32>) {
    let half = one_ended(kind);
    let n = 60;
    let end = if half { 0.5 } else { 1.0 };
    let mut pts = Vec::with_capacity(n + 1);
    for i in 0..=n {
        let u = end * i as f32 / n as f32;
        let v = if half {
            let mut table = [Partial {
                ratio: 0.0,
                m: 0,
                n: 0,
            }; MAX_MODES];
            if partials(kind, &mut table) == 0 {
                0.0
            } else {
                shape(kind, &table[0], u as f64) as f32
            }
        } else {
            mode0(kind, u)
        };
        pts.push((u, v));
    }
    let peak = pts.iter().fold(1e-6f32, |a, (_, v)| a.max(v.abs()));
    for q in &mut pts {
        q.1 /= peak;
    }
    let mut nodes = Vec::new();
    for w in pts.windows(2) {
        if (w[0].1 > 0.0) != (w[1].1 > 0.0) && w[0].1 != 0.0 {
            let f = w[0].1 / (w[0].1 - w[1].1);
            let u = w[0].0 + (w[1].0 - w[0].0) * f;
            // An end is held, not a node inside it.
            if u > 0.03 && u < 0.97 {
                nodes.push(u);
            }
        }
    }
    (pts, nodes)
}

/// The exciter at its strike point (`x`, the object's top `y`): the handle that moves
/// `exc.pos`, with its grip marks either side.
fn exciter_handle(b: &mut Brush, m: &Map, p: &FidesInk, kind: ExciterKind, x: f32, y: f32) {
    let k = m.k;
    let hy = y - 9.0;
    match kind {
        ExciterKind::Mallet => {
            b.segment(
                m.p(x + 4.0, hy - 6.0),
                m.p(x + 44.0, hy - 56.0),
                3.0 * k,
                p.stick,
                true,
            );
            b.segment(
                m.p(x + 4.0, hy - 6.0),
                m.p(x + 44.0, hy - 56.0),
                1.2 * k,
                with_alpha(p.stick_hi, 0.8),
                true,
            );
            let c = m.p(x, hy);
            b.circle(c, 9.0 * k, Fill::Solid(p.head));
            let spot = c + vec2(-0.1, -0.15) * 9.0 * k;
            b.radial(
                Rect::from_center_size(c, vec2(18.0, 18.0) * k),
                spot,
                vec2(7.0, 7.0) * k,
                &[
                    (0.0, mix(p.head, p.white, 0.35)),
                    (1.0, with_alpha(p.head, 0.0)),
                ],
                12,
            );
            b.circle_stroke(c, 9.0 * k, 0.8 * k, with_alpha(p.head_edge, 0.6));
        }
        ExciterKind::Pluck => {
            let pts: Vec<Pos2> = (0..=32)
                .map(|i| {
                    let a = i as f32 / 32.0 * std::f32::consts::TAU;
                    m.p(x + 7.0 * a.cos(), hy - 2.0 + 9.0 * a.sin())
                })
                .collect();
            b.polygon(&pts, p.stick_hi);
            b.polyline(&pts, 1.0 * k, p.p_ink);
            b.segment(
                m.p(x - 4.0, hy - 9.0),
                m.p(x + 4.0, hy - 9.0),
                1.0 * k,
                p.p_dim,
                true,
            );
        }
        ExciterKind::Pick => {
            let tri = [
                m.p(x, y - 1.0),
                m.p(x + 8.0, y - 19.0),
                m.p(x - 8.0, y - 19.0),
            ];
            b.polygon(&tri, p.head);
            let mut ring = tri.to_vec();
            ring.push(tri[0]);
            b.polyline(&ring, 0.8 * k, p.head_edge);
        }
        ExciterKind::Bow => {
            b.segment(
                m.p(x - 46.0, y - 3.0),
                m.p(x + 46.0, y - 3.0),
                1.0 * k,
                p.p_ink,
                false,
            );
            let mut stick = Vec::with_capacity(17);
            for i in 0..=16 {
                let u = i as f32 / 16.0;
                let bow = 4.0 * u * (1.0 - u);
                stick.push(m.p(x - 46.0 + 92.0 * u, y - 10.0 + bow));
            }
            b.polyline(&stick, 2.4 * k, p.stick);
            b.rrect(
                m.r(x + 40.0, y - 12.0, 9.0, 9.0),
                1.5 * k,
                Fill::Solid(p.head),
            );
        }
        ExciterKind::Noise => {
            let mut s = 7u32;
            for _ in 0..22 {
                s = s.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                let a = (s >> 8) as f32 / 16_777_216.0;
                s = s.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                let c = (s >> 8) as f32 / 16_777_216.0;
                b.circle(
                    m.p(x - 12.0 + 24.0 * a, hy - 8.0 + 14.0 * c),
                    1.3 * k,
                    Fill::Solid(p.p_copper),
                );
            }
        }
        ExciterKind::Input => {
            b.rrect(
                m.r(x - 4.0, hy - 16.0, 8.0, 13.0),
                2.0 * k,
                Fill::Solid(p.p_ink),
            );
            b.segment(m.p(x, hy - 3.0), m.p(x, y - 1.0), 2.0 * k, p.p_copper, true);
            b.segment(
                m.p(x, hy - 16.0),
                m.p(x + 10.0, hy - 30.0),
                1.4 * k,
                p.p_ink,
                true,
            );
        }
    }
    for d in [-1.0f32, 1.0] {
        b.segment(
            m.p(x + d * 13.0, hy),
            m.p(x + d * 17.0, hy),
            1.4 * k,
            p.p_copper,
            false,
        );
    }
}

/// The microphone at its point: a teal head on its stem, with grip marks.
fn mic(b: &mut Brush, m: &Map, p: &FidesInk, x: f32, y: f32) {
    let k = m.k;
    b.circle(m.p(x, y - 8.0), 5.0 * k, Fill::Solid(p.p_teal));
    for d in [-1.0f32, 1.0] {
        b.segment(
            m.p(x + d * 9.0, y - 8.0),
            m.p(x + d * 13.0, y - 8.0),
            1.4 * k,
            p.p_teal,
            false,
        );
    }
    b.rect(m.r(x - 1.0, y - 3.0, 2.0, 3.0), Fill::Solid(p.p_teal));
}

/// B under A's middle: a closed tube (its foot dark), an open pipe, or B's template in a
/// box; its letter on it; joined to A when A drives it.
fn resonator_b(b: &mut Brush, s: &Style, m: &Map, p: &FidesInk, fs: &FidesSettings) {
    let k = m.k;
    let bot = BY + BH;
    let tx = bar_x(0.5);
    let r = m.r(tx - 20.0, bot + 8.0, 40.0, 52.0);
    let stops = [(0.0, p.tube0), (0.5, p.tube1), (1.0, p.tube2)];
    // Its body lit from the left: strips across its width.
    for i in 0..20 {
        let u = (i as f32 + 0.5) / 20.0;
        let c = if u < 0.5 {
            mix(stops[0].1, stops[1].1, u * 2.0)
        } else {
            mix(stops[1].1, stops[2].1, (u - 0.5) * 2.0)
        };
        let x = r.left() + r.width() * i as f32 / 20.0;
        b.rect(
            Rect::from_min_max(
                pos2(x, r.top()),
                pos2(x + r.width() / 20.0 + 0.3, r.bottom()),
            ),
            Fill::Solid(c),
        );
    }
    b.rrect_stroke(r, 3.0 * k, 1.2 * k, p.p_ink);
    match fs.b.kind {
        ResKind::Tube => b.rrect(
            m.r(tx - 20.0, bot + 54.0, 40.0, 6.0),
            2.0 * k,
            Fill::Solid(p.p_ink),
        ),
        ResKind::Pipe => {}
        kind => super::marks::resonator(b, kind as usize, m.p(tx, bot + 16.0), k * 0.8, p.p_dim),
    }
    let joint = [m.p(tx, bot + 1.0), m.p(tx, bot + 7.0)];
    if fs.serial {
        b.segment(joint[0], joint[1], k, p.p_dim, false);
    } else {
        b.dashed(&joint, k, p.p_dim, 1.5 * k, 1.5 * k);
    }
    letter(b, s, m, p, (tx, bot + 32.0), "B");
}

/// A resonator's letter in its circle.
fn letter(b: &mut Brush, s: &Style, m: &Map, p: &FidesInk, (x, y): (f32, f32), word: &str) {
    let k = m.k;
    b.circle(m.p(x, y), 8.0 * k, Fill::Solid(p.paper));
    b.circle_stroke(m.p(x, y), 8.0 * k, k, p.p_ink);
    sans(11.0, p.p_ink, true).put(
        b,
        s,
        m,
        (x, y + 4.0),
        20.0,
        Align2::CENTER_CENTER,
        Src::Str(word),
    );
}

/// The ladder's key in one row: each mark beside its word.
fn legend(b: &mut Brush, s: &Style, m: &Map, p: &FidesInk, ctx: &egui::Context, kind: ExciterKind) {
    let k = m.k;
    let (mut x, y) = (LX0 - 40.0, UP_TOP - 15.0);
    let this = match kind {
        ExciterKind::Pluck => "face.fides.legend.pluck",
        ExciterKind::Pick => "face.fides.legend.pick",
        _ => "face.fides.legend.mallet",
    };
    let items: &[(u8, &str)] = if impulsive(kind) {
        &[
            (0, this),
            (1, "face.fides.legend.hard"),
            (2, "face.fides.legend.contact"),
            (3, "face.fides.legend.node"),
            (4, "face.fides.legend.rings"),
        ]
    } else {
        &[
            (0, "face.fides.legend.heard"),
            (3, "face.fides.legend.node"),
            (4, "face.fides.legend.rings"),
        ]
    };
    for (mark, key) in items {
        match mark {
            0 => b.rect(m.r(x, y - 9.0, 7.0, 10.0), Fill::Solid(p.p_copper)),
            1 => b.rrect_stroke(m.r(x, y - 9.0, 7.0, 10.0), 0.5 * k, k, p.p_copper),
            2 => {
                b.dashed(
                    &[m.p(x - 2.0, y - 4.0), m.p(x + 12.0, y - 4.0)],
                    1.3 * k,
                    p.p_copper,
                    5.0 * k,
                    3.0 * k,
                );
                x += 6.0;
            }
            3 => {
                b.segment(
                    m.p(x, y - 8.0),
                    m.p(x + 6.0, y - 2.0),
                    1.1 * k,
                    p.p_dim,
                    false,
                );
                b.segment(
                    m.p(x, y - 2.0),
                    m.p(x + 6.0, y - 8.0),
                    1.1 * k,
                    p.p_dim,
                    false,
                );
            }
            _ => b.rect(m.r(x, y - 9.0, 6.0, 10.0), Fill::Solid(p.p_teal)),
        }
        let ink = if *mark == 4 { p.p_teal } else { p.p_ink };
        let w = tw(ctx, s, m, &sans(11.0, ink, false), Src::Key(key));
        sans(11.0, ink, false).put(
            b,
            s,
            m,
            (x + 11.0, y),
            w + 4.0,
            Align2::LEFT_CENTER,
            Src::Key(key),
        );
        x += 11.0 + w + 14.0;
    }
}

/// Seconds as the ladder writes them: `0.24 s`, `1.4 s`, `12 s`.
fn secs(t: f32) -> String {
    if t < 1.0 {
        format!("{t:.2}\u{a0}s")
    } else if t < 10.0 {
        format!("{t:.1}\u{a0}s")
    } else {
        format!("{t:.0}\u{a0}s")
    }
}

/// The partials on one log axis: up, how loud each is struck and heard; down, how long it
/// rings. Writes how many it drew into `hits`.
#[allow(clippy::too_many_arguments)]
fn ladder_view(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &FidesInk,
    ctx: &egui::Context,
    fs: &FidesSettings,
    now: &Now,
    hits: &mut Hits,
) {
    let k = m.k;
    let mut rungs_buf = [Rung::default(); 24];
    let n = rungs(fs, now, &mut rungs_buf);
    let shown: Vec<Rung> = rungs_buf[..n]
        .iter()
        .copied()
        .filter(|r| r.ratio <= 66.0)
        .collect();
    let lo = shown
        .iter()
        .fold(0.8f32, |a, r| a.min(r.ratio * 0.85))
        .max(0.1);
    let lad_x = |r: f32| lad_x(r, lo);
    // The lower lane: the board's 14 points a decade from 10 ms, closer when it rings longer.
    let tmax = shown.iter().fold(0.0101f32, |a, r| a.max(r.t60));
    let decades = (tmax / 0.01).log10();
    let dec = if decades * DN_PX <= DN_ROOM {
        DN_PX
    } else {
        DN_ROOM / decades
    };
    let dn = |t: f32| ((t.max(0.0101) / 0.01).log10() * dec).max(1.0);
    // The first two partials' times, beside their bars, where they clear the next bar.
    let mut labels: Vec<(f32, f32, f32, String)> = Vec::new();
    for (i, r) in shown.iter().enumerate().take(2) {
        let text = secs(r.t60);
        let x = lad_x(r.ratio) + 7.0 + if i == 0 { 1.0 } else { 0.0 };
        let w = tw(ctx, s, m, &mono(11.0, p.p_teal), Src::Str(&text));
        let next = shown.get(i + 1).map_or(f32::MAX, |q| lad_x(q.ratio) - 3.0);
        if x + w + 2.0 < next {
            labels.push((x, LAX + 2.0 + dn(r.t60) - 1.0, w, text));
        }
    }
    // The scales in the gutter.
    for v in [0.0f32, -24.0, -48.0] {
        let y = db_y(v);
        b.dashed(
            &[m.p(LX0 - 6.0, y), m.p(LX1, y)],
            0.7 * k,
            p.p_grid2,
            3.0 * k,
            3.0 * k,
        );
        let word = if v == 0.0 {
            "0\u{a0}dB".to_string()
        } else {
            format!("\u{2212}{:.0}\u{a0}dB", -v)
        };
        mono(11.0, p.p_dim).put(
            b,
            s,
            m,
            (LX0 - 10.0, y + 4.0),
            60.0,
            Align2::RIGHT_CENTER,
            Src::Str(&word),
        );
    }
    let mut last_y = f32::MIN;
    for (t, word) in [
        (0.1f32, "0.1\u{a0}s"),
        (1.0, "1\u{a0}s"),
        (10.0, "10\u{a0}s"),
    ] {
        let y = LAX + 2.0 + (t / 0.01).log10() * dec;
        if y > LAX + 2.0 + DN_ROOM + 0.5 || y - last_y < 11.0 {
            continue;
        }
        last_y = y;
        // The line breaks round a time written on it.
        let mut x = LX0 - 6.0;
        for (lx, ly, w, _) in &labels {
            if (ly - 9.0..ly + 2.0).contains(&y) && *lx > x {
                b.dashed(
                    &[m.p(x, y), m.p(lx - 4.0, y)],
                    0.7 * k,
                    p.p_grid2,
                    3.0 * k,
                    3.0 * k,
                );
                x = lx + w + 4.0;
            }
        }
        b.dashed(
            &[m.p(x, y), m.p(LX1, y)],
            0.7 * k,
            p.p_grid2,
            3.0 * k,
            3.0 * k,
        );
        mono(11.0, p.p_dim).put(
            b,
            s,
            m,
            (LX0 - 10.0, y + 4.0),
            60.0,
            Align2::RIGHT_CENTER,
            Src::Str(word),
        );
    }
    b.segment(m.p(LX0 - 6.0, LAX), m.p(LX1, LAX), 1.1 * k, p.p_ink, false);
    // From the first octave over the ladder's left end: ×0.5 under a bell's hum.
    let mut r = lo.log2().ceil().exp2();
    while r <= 64.0 {
        let x = lad_x(r);
        b.segment(m.p(x, LAX + 38.0), m.p(x, LAX + 42.0), k, p.p_dim, false);
        let word = if r < 1.0 {
            format!("\u{d7}{r}")
        } else {
            format!("\u{d7}{r:.0}")
        };
        mono(11.0, p.p_dim).put(
            b,
            s,
            m,
            (x, PAPER.3 - 8.0),
            40.0,
            Align2::CENTER_CENTER,
            Src::Str(&word),
        );
        r *= 2.0;
    }
    legend(b, s, m, p, ctx, fs.exc.kind);
    // The contact's spectrum, dashed, down to the floor.
    if impulsive(fs.exc.kind) {
        let reference = contact(now.f0, fs.exc.contact_ms);
        let mut pts = Vec::with_capacity(182);
        for i in 0..=180 {
            let r = lo * (80.0 / lo).powf(i as f32 / 180.0);
            let v = db(contact(r * now.f0, fs.exc.contact_ms) / reference);
            if v < DB_LO || r > 64.0 {
                break;
            }
            pts.push(m.p(lad_x(r), db_y(v)));
        }
        b.dashed(
            &pts,
            1.3 * k,
            with_alpha(p.p_copper, 0.95),
            5.0 * k,
            3.0 * k,
        );
    }
    for r in &shown {
        let x = lad_x(r.ratio);
        if r.allow > DB_LO {
            let y = db_y(r.allow);
            b.rrect_stroke(m.r(x - 4.0, y, 8.0, LAX - y), 0.5 * k, k, p.p_copper);
            if r.heard > DB_LO {
                let yh = db_y(r.heard);
                b.rect(m.r(x - 4.0, yh, 8.0, LAX - yh), Fill::Solid(p.p_copper));
            }
        } else {
            b.segment(
                m.p(x - 3.0, LAX - 6.0),
                m.p(x + 3.0, LAX - 12.0),
                1.1 * k,
                p.p_dim,
                false,
            );
            b.segment(
                m.p(x - 3.0, LAX - 12.0),
                m.p(x + 3.0, LAX - 6.0),
                1.1 * k,
                p.p_dim,
                false,
            );
        }
        b.rrect(
            m.r(x - 3.0, LAX + 2.0, 6.0, dn(r.t60)),
            0.5 * k,
            Fill::Solid(p.p_teal),
        );
    }
    for (x, y, w, text) in &labels {
        mono(11.0, p.p_teal).put(
            b,
            s,
            m,
            (*x, *y),
            w + 4.0,
            Align2::LEFT_CENTER,
            Src::Str(text),
        );
        hits.values
            .push(("t60".into(), text.replace('\u{a0}', " ")));
    }
    hits.rungs = shown.len();
}

/// The plan: the paper, the resonator, B, the handles and their wells, the captions and
/// the ladder; the handles take their drags.
#[allow(clippy::too_many_arguments)]
pub fn plan(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &FidesInk,
    hits: &mut Hits,
    track: TrackId,
    spec: &NativeSpec,
    fs: &FidesSettings,
    now: &Now,
    night: f32,
) {
    let ctx = ui.ctx().clone();
    let k = m.k;
    let kind = fs.a.kind;
    let pos = spec.get("exc.pos").clamp(0.01, 0.5);
    let listen = spec.get("a.listen").clamp(0.01, 0.5);
    let left = one_ended(kind);
    let (xs, xm) = (bar_x(pos), bar_x(if left { listen } else { 1.0 - listen }));
    let top_at = |u: f32| outline(kind, u).map_or(BY + BH * 0.5 - 1.0, |o| o.0);
    let pos_text = super::value_text(spec, "exc.pos");
    let listen_text = super::value_text(spec, "a.listen");
    let pos_name = t("fides.exc.pos");
    let listen_name = t("fides.res.listen");
    hits.plan = m.r(PAPER.0, PAPER.1, PAPER.2 - PAPER.0, PAPER.3 - PAPER.1);
    let wells = with_brush(&ui.painter_at(hits.plan), |b| {
        paper(b, m, p, night);
        // The extension lines and the two dimension lines.
        b.segment(m.p(BX0, BY - 4.0), m.p(BX0, 82.0), 0.8 * k, p.p_dim, false);
        b.segment(m.p(BX1, BY - 4.0), m.p(BX1, 66.0), 0.8 * k, p.p_dim, false);
        if left {
            b.segment(m.p(BX0, 82.0), m.p(BX0, 66.0), 0.8 * k, p.p_dim, false);
        }
        b.dashed(
            &[m.p(xm, BY - 14.0), m.p(xm, 66.0)],
            0.8 * k,
            p.p_teal,
            2.0 * k,
            2.0 * k,
        );
        let pw = dim_line(
            b,
            s,
            m,
            &ctx,
            (BX0, (xs - 10.0).max(BX0 + 8.0), 88.0),
            p.p_copper,
            &pos_name,
            &pos_text,
        );
        let span = if left { (BX0, xm) } else { (xm, BX1) };
        let lw = dim_line(
            b,
            s,
            m,
            &ctx,
            (span.0, span.1, 72.0),
            p.p_teal,
            &listen_name,
            &listen_text,
        );
        if xm > xs {
            b.segment(
                m.p(xs, 88.0),
                m.p(xm, 88.0),
                k,
                with_alpha(p.p_copper, 0.45),
                false,
            );
        }
        // Position's modulation, laid along its own line from the strike to where it reaches.
        for c in
            cantus_core::inst::modulation::connections(spec).filter(|c| c.dst == "exc.pos" && c.on)
        {
            let family = crate::views::inst::source_family(c.src);
            let ink = if family == crate::kit::Function::Mod {
                p.p_mod
            } else {
                mix(crate::kit::skin::cue_hue(s, family), p.p_ink, 0.4)
            };
            let turn = (pos - 0.01) / 0.49;
            let reach = 0.01 + (turn + c.amount).clamp(0.0, 1.0) * 0.49;
            b.segment(m.p(xs, 84.0), m.p(bar_x(reach), 84.0), 2.0 * k, ink, false);
        }
        elevation(b, m, p, fs);
        let (line, nodes) = mode_line(kind);
        let half = one_ended(kind);
        let mid = BY + BH * 0.5;
        let pts: Vec<Pos2> = line
            .iter()
            .map(|(u, v)| m.p(bar_x(*u), mid - 9.0 * v))
            .collect();
        b.polyline(&pts, 1.1 * k, with_alpha(p.p_teal, 0.85));
        let bot = BY + BH;
        let mut named = 0;
        for u in nodes.iter().copied() {
            let x = bar_x(u);
            if matches!(kind, ResKind::Bar | ResKind::Marimba) {
                b.circle(m.p(x, BY + 7.0), 2.8 * k, Fill::Solid(p.paper));
                b.circle_stroke(m.p(x, BY + 7.0), 2.8 * k, k, p.p_ink);
            }
            b.segment(
                m.p(x, bot + 2.0),
                m.p(x, bot + 12.0),
                0.9 * k,
                p.p_dim,
                false,
            );
            let clear = !fs.b_on || (x - bar_x(0.5)).abs() > 36.0;
            if clear && named < 4 && !half {
                sans(11.0, p.p_dim, false).put(
                    b,
                    s,
                    m,
                    (x, bot + 24.0),
                    60.0,
                    Align2::CENTER_CENTER,
                    Src::Key("face.fides.node"),
                );
                named += 1;
            }
        }
        if fs.b_on {
            resonator_b(b, s, m, p, fs);
        }
        letter(b, s, m, p, (BX0 + 14.0, BY + BH * 0.5), "A");
        // What A and B are, and the note it is drawn for.
        let mut rb = [(0f32, 0f32); 24];
        let count = super::super::ladder(fs, &mut rb);
        let a_line = if kind.is_guide() {
            tf("face.fides.a_guide", &[("kind", &res_name(kind, false))])
        } else {
            tf(
                "face.fides.a_line",
                &[("kind", &res_name(kind, false)), ("n", &count.to_string())],
            )
        };
        sans(12.0, p.p_ink, false).put(
            b,
            s,
            m,
            (BX0 + 4.0, bot + 44.0),
            196.0,
            Align2::LEFT_CENTER,
            Src::Str(&a_line),
        );
        if fs.b_on {
            let key = if fs.serial {
                "face.fides.b_serial"
            } else {
                "face.fides.b_parallel"
            };
            let b_line = tf(key, &[("kind", &res_name(fs.b.kind, true))]);
            sans(12.0, p.p_ink, false).put(
                b,
                s,
                m,
                (BX0 + 4.0, bot + 60.0),
                196.0,
                Align2::LEFT_CENTER,
                Src::Str(&b_line),
            );
        }
        let note = format!(
            "{} \u{b7} {:.1} Hz",
            crate::controllers::note_name(now.key),
            now.f0
        );
        mono(12.0, p.p_ink).put(
            b,
            s,
            m,
            (BX1, bot + 44.0),
            200.0,
            Align2::RIGHT_CENTER,
            Src::Str(&note),
        );
        hits.values.push(("note".into(), note));
        hits.values.push(("a_line".into(), a_line));
        mic(
            b,
            m,
            p,
            xm,
            top_at(if left { listen } else { 1.0 - listen }),
        );
        exciter_handle(b, m, p, fs.exc.kind, xs, top_at(pos));
        ladder_view(b, s, m, p, &ctx, fs, now, hits);
        (pw, lw)
    });
    // The handles: the strike (the resonator and the exciter over it), then the mic on top.
    let strike = Rect::from_min_max(m.p(BX0 - 6.0, BY - 30.0), m.p(BX1 + 6.0, BY + BH + 4.0));
    let mic_r = m.r(xm - 15.0, BY - 22.0, 30.0, 20.0);
    for (key, area, name, tip, from_right) in [
        ("exc.pos", strike, &pos_name, "face.fides.pos_tip", false),
        (
            "a.listen",
            mic_r,
            &listen_name,
            "face.fides.listen_tip",
            !left,
        ),
    ] {
        let id = egui::Id::new(("fides-plan-handle", track.0, key));
        let resp = ui.interact(area, id, Sense::click_and_drag());
        if resp.dragged() || resp.clicked() {
            if let Some(pt) = resp.interact_pointer_pos() {
                let u = ((pt.x - m.p(BX0, 0.0).x) / m.s(BX1 - BX0)).clamp(0.0, 1.0);
                let u = if from_right { 1.0 - u } else { u };
                let v = if u > 0.5 { 1.0 - u } else { u };
                app.set_inst_value(track, key, v.clamp(0.01, 0.5), true);
            }
        }
        if resp.drag_stopped() || resp.clicked() {
            app.end_gesture();
        }
        if resp.hovered() || resp.dragged() {
            ctx.set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
            crate::kit::hint::set_text(&ctx, name, &t(tip), crate::kit::hint::Caps::NONE);
        }
        hits.note(format!("handle.{key}"), area);
    }
    // Their wells: the kit's cell, every gesture of a knob.
    number(
        app,
        ui,
        s,
        m,
        p,
        hits,
        track,
        spec,
        "exc.pos",
        wells.0,
        Look::Paper,
    );
    number(
        app,
        ui,
        s,
        m,
        p,
        hits,
        track,
        spec,
        "a.listen",
        wells.1,
        Look::Paper,
    );
}
