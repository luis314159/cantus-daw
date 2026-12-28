//! «Cajones»'s glass (round 51, sixth batch; `tools/design/r51faces6/purus.py`): the
//! spectrogram across the top of the bench — what is heard warm, what each repair took out
//! blue over it, the hum's harmonics marked on its scale — and each drawer's own picture
//! from its law: the hum's comb of notches over the harmonics as heard with the first
//! notch magnified (its width a bracket at −3 dB, its depth in words, the zoom worked out
//! from the two scales); the clicks' last six seconds with their lane and how a click is
//! rebuilt; the room's tail before and after with the early part kept.
//!
//! What moves comes from the meters: the columns and the clicks from today's
//! [`Picture`] (the slot's analyser tap and the engine's telemetry), the harmonics' levels
//! and the fundamental followed, the decay in use. The notches and the tail's reduction are
//! the settings drawn through the unit's laws, so a knob and its picture never disagree.

use super::cajones_parts::{cond, glass, mono, sans, text_w, BLACK, WHITE};
use super::picture::{frac, Picture, COLS, HI_HZ, ROWS};
use super::screen::{Plot, TailGeom};
use crate::kit::color::{mix, with_alpha};
use crate::kit::skin::boards::PurusInk;
use crate::kit::text::Src;
use crate::kit::{Brush, Fill, Style};
use cantus_core::EffectSpec;
use cantus_dsp::math;
use egui::{pos2, Align2, Pos2, Rect};

use super::super::board::Map;

/// The spectrogram's window (board).
pub const SPECTRUM: (f32, f32, f32, f32) = (34.0, 94.0, 966.0, 236.0);

/// What the glass reads this frame.
pub(super) struct Now<'a> {
    pub spec: &'a EffectSpec,
    pub pic: &'a Picture,
    /// The engine's telemetry came this frame (else the settings stand in for it).
    pub seen: bool,
}

impl Now<'_> {
    fn on(&self, key: &str) -> bool {
        self.spec.get(key) >= 0.5
    }

    /// The hum's fundamental: as the engine follows it, or as set.
    pub fn f0(&self) -> f32 {
        if self.seen && self.pic.hum_hz > 1.0 {
            self.pic.hum_hz
        } else {
            self.spec.get("hhz")
        }
    }

    fn harmonics(&self) -> usize {
        self.spec.get("hharm").round().clamp(1.0, 16.0) as usize
    }
}

/// One harmonic's notch, dB (the board's `notch_db`): H = 1 − (1 − g)·BP, BP a band-pass
/// whose −3 dB width is `width`, g the depth's gain.
fn notch_db(f: f32, at: f32, width: f32, depth_db: f32) -> f32 {
    let g = math::db_to_gain(-depth_db);
    let x = (f - at) / (width * 0.5).max(1e-3);
    let bp = 1.0 / (1.0 + x * x).sqrt();
    let h = (1.0 - (1.0 - g) * bp).abs();
    20.0 * math::log10(h.max(1e-6))
}

/// The room's tail, dB (the board's `tail_db`): −60 dB at T60; after the early part kept,
/// taken down by `amount_db`.
fn tail_db(t: f32, t60: f32, amount_db: f32, keep_s: f32) -> f32 {
    let mut d = -60.0 * t / t60.max(0.01);
    if t > keep_s {
        d -= amount_db;
    }
    d.max(-66.0)
}

/// The spectrogram's plot as today's screen lays one (the comb's drag reads it): the scale
/// with the hum's marks the rail, the columns the picture.
pub(super) fn plot(m: &Map) -> Plot {
    let (x, y, w, h) = SPECTRUM;
    let (px0, px1, py0, py1) = (x + 78.0, x + w - 14.0, y + 34.0, y + h - 26.0);
    Plot {
        glass: m.r(x, y, w, h),
        head: Rect::NOTHING,
        rail: Rect::from_min_max(m.p(x + 8.0, py0), m.p(px0, py1)),
        spec: Rect::from_min_max(m.p(px0, py0), m.p(px1, py1)),
        clicks: Rect::NOTHING,
        tail: Rect::NOTHING,
    }
}

/// The room's tail plot in its picture at board `(x, y, w, h)`: its 0 … −60 dB span and
/// the seconds it shows (the tail's drag reads it).
pub(super) fn tail_geom(
    ctx: &egui::Context,
    s: &Style,
    m: &Map,
    (x, y, w, h): (f32, f32, f32, f32),
) -> TailGeom {
    let py0 = y + tail_top(ctx, s, m, w);
    let (px0, px1, py1) = (x + 44.0, x + w - 12.0, y + h - 26.0);
    TailGeom {
        plot: Rect::from_min_max(m.p(px0, py0), m.p(px1, py0 + (py1 - py0) * 60.0 / 66.0)),
        span_s: TAIL_S,
    }
}

/// The room's legend: before, after (or when on), early kept.
const TAIL_LEGEND: [&str; 4] = [
    "face.purus.before",
    "face.purus.after",
    "face.purus.when_on",
    "face.purus.early_kept",
];

/// The room's title and legend widths (board): the title's, and the legend's with the
/// longer of its two middle words (so the layout never moves when the module switches).
fn tail_widths(ctx: &egui::Context, s: &Style, m: &Map) -> (f32, f32) {
    let words = sans(11.0, WHITE);
    let title = text_w(
        ctx,
        s,
        m,
        &cond(11.0, WHITE, 0.08),
        Src::Key("purus.d.tail"),
    );
    let w = |key: &str| 18.0 + text_w(ctx, s, m, &words, Src::Key(key));
    let legend = w(TAIL_LEGEND[0]) + w(TAIL_LEGEND[1]).max(w(TAIL_LEGEND[2])) + w(TAIL_LEGEND[3]);
    (title, legend + 18.0)
}

/// Whether the legend takes a row of its own under the title (where a language or a larger
/// text size leaves it no room beside it).
fn tail_wraps(ctx: &egui::Context, s: &Style, m: &Map, w: f32) -> bool {
    let (title, legend) = tail_widths(ctx, s, m);
    10.0 + title + 10.0 + legend + 10.0 > w
}

/// The plot's top under the picture's top (board): under the title, or under the legend's
/// own row.
fn tail_top(ctx: &egui::Context, s: &Style, m: &Map, w: f32) -> f32 {
    if tail_wraps(ctx, s, m, w) {
        50.0
    } else {
        30.0
    }
}

/// The seconds the room's tail shows.
const TAIL_S: f32 = 1.2;

/// A legend's swatch.
enum Swatch {
    Box(egui::Color32),
    Needle(egui::Color32),
}

/// The spectrogram (the board's `spectrogram`): its legend, its scale, the columns of the
/// last six seconds, the hum's harmonics marked by the scale.
pub(super) fn spectrogram(b: &mut Brush, s: &Style, m: &Map, p: &PurusInk, now: &Now<'_>) {
    let k = m.k;
    let (x, y, w, h) = SPECTRUM;
    glass(b, m, p, SPECTRUM);
    let ctx = b.ctx().clone();
    let words = cond(11.0, p.g_ink, 0.08);
    let mut lx = x + 16.0;
    for (sw, key) in [
        (Swatch::Box(p.warm), "purus.d.heard"),
        (Swatch::Box(p.blue), "purus.d.removed"),
        (Swatch::Needle(p.yel), "purus.d.harmonics"),
    ] {
        match sw {
            Swatch::Box(c) => b.rrect(m.r(lx, y + 12.0, 14.0, 9.0), 2.0 * k, Fill::Solid(c)),
            Swatch::Needle(c) => {
                b.hline(
                    m.p(lx, 0.0).x,
                    m.p(lx + 14.0, 0.0).x,
                    m.p(0.0, y + 16.5).y,
                    2.0 * k,
                    c,
                );
                b.circle(m.p(lx + 3.0, y + 16.5), 3.0 * k, Fill::Solid(c));
            }
        }
        let tw = text_w(&ctx, s, m, &words, Src::Key(key));
        words.put(
            b,
            s,
            m,
            (lx + 20.0, y + 21.0),
            tw + 4.0,
            Align2::LEFT_CENTER,
            Src::Key(key),
        );
        lx += 20.0 + tw + 18.0;
    }
    let (px0, px1, py0, py1) = (x + 78.0, x + w - 14.0, y + 34.0, y + h - 26.0);
    let fy = |f: f32| py1 - (py1 - py0) * frac(f);
    let scale = mono(11.0, p.g_dim);
    for (f, word) in [
        (50.0f32, "50 Hz"),
        (100.0, "100 Hz"),
        (200.0, "200 Hz"),
        (500.0, "500 Hz"),
        (1_000.0, "1 kHz"),
        (2_000.0, "2 kHz"),
        (5_000.0, "5 kHz"),
        (10_000.0, "10 kHz"),
    ] {
        scale.put(
            b,
            s,
            m,
            (px0 - 22.0, fy(f) + 4.0),
            52.0,
            Align2::RIGHT_CENTER,
            Src::Str(word),
        );
    }
    // The ground, then each column: what is heard warm, what was taken out blue over it
    // (listening to what is removed, only that).
    let ground = mix(BLACK, p.warm, 0.07);
    let area = Rect::from_min_max(m.p(px0, py0), m.p(px1, py1));
    b.rect(area, Fill::Solid(ground));
    let delta = ["hdelta", "cdelta", "vdelta"].iter().any(|d| now.on(d));
    let cw = area.width() / COLS as f32;
    let rh = area.height() / ROWS as f32;
    let first = COLS.saturating_sub(now.pic.cols.len());
    for (i, col) in now.pic.cols.iter().enumerate() {
        let x0 = area.left() + (first + i) as f32 * cw;
        for (r, (h, g)) in col.heard.iter().zip(col.removed.iter()).enumerate() {
            let y1 = area.bottom() - r as f32 * rh;
            let cell = Rect::from_min_max(pos2(x0, y1 - rh), pos2(x0 + cw + 0.3, y1 + 0.3));
            let heard = f32::from(*h) / 255.0;
            let gone = f32::from(*g) / 255.0;
            if delta {
                if heard > 0.04 {
                    b.rect(
                        cell,
                        Fill::Solid(with_alpha(p.blue, math::powf(heard, 1.4))),
                    );
                }
                continue;
            }
            if heard < 0.04 && gone < 0.04 {
                continue;
            }
            let mut c = mix(ground, p.warm, (heard * 1.1).min(1.0));
            if gone > 0.04 {
                c = mix(c, p.blue, (gone * 1.2).min(0.9));
            }
            b.rect(cell, Fill::Solid(c));
        }
    }
    if now.pic.waiting() && now.pic.cols.is_empty() {
        sans(12.0, p.g_dim).put(
            b,
            s,
            m,
            ((px0 + px1) * 0.5, (py0 + py1) * 0.5 + 4.0),
            px1 - px0 - 20.0,
            Align2::CENTER_CENTER,
            Src::Key("purus.d.waiting"),
        );
    }
    // The hum's harmonics by the scale.
    if now.on("hon") {
        let f0 = now.f0();
        for n in 1..=now.harmonics() {
            let f = f0 * n as f32;
            if f > HI_HZ {
                break;
            }
            let yy = fy(f);
            b.circle(m.p(px0 - 10.0, yy), 3.0 * k, Fill::Solid(p.yel));
            b.hline(
                m.p(px0 - 10.0, 0.0).x,
                m.p(px0 - 3.0, 0.0).x,
                m.p(0.0, yy).y,
                1.5 * k,
                p.yel,
            );
        }
    }
    let foot = sans(11.0, p.g_dim);
    foot.put(
        b,
        s,
        m,
        (px0, y + h - 9.0),
        200.0,
        Align2::LEFT_CENTER,
        Src::Key("purus.d.ago"),
    );
    foot.put(
        b,
        s,
        m,
        (px1, y + h - 9.0),
        120.0,
        Align2::RIGHT_CENTER,
        Src::Key("purus.d.now"),
    );
}

/// The hum's picture (the board's `hum_picture`) at board `(x, y, w, h)`: the notches the
/// unit sets (the top lane, 0 … −40 dB) over the harmonics as heard (the bottom lane, amber
/// needles −20 … −80 dBFS) on one frequency axis; the first notch magnified at the right.
pub(super) fn hum(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &PurusInk,
    (x, y, w, h): (f32, f32, f32, f32),
    now: &Now<'_>,
) {
    let k = m.k;
    glass(b, m, p, (x, y, w, h));
    let ctx = b.ctx().clone();
    let on = now.on("hon");
    let f0 = now.f0();
    let harm = now.harmonics();
    let (width, depth) = (now.spec.get("hwidth"), now.spec.get("hdepth"));
    let mx = x + w - 116.0;
    let label = cond(11.0, p.g_dim, 0.08);
    // The comb starts at the board's 34; the first bar stands clear of the bars' "As
    // heard" (later where a language or a larger text size needs it): the words are never
    // cut, and the numbers keep the board's room (×1 … ×8 all printed).
    let heard_w = text_w(&ctx, s, m, &label, Src::Key("face.purus.as")).max(text_w(
        &ctx,
        s,
        m,
        &label,
        Src::Key("face.purus.heard"),
    ));
    let ax1 = mx - 14.0;
    let first = x + 8.0 + heard_w + 6.0;
    let hn = harm.max(1) as f32;
    let ax0 = (x + 34.0).max((first * (hn + 1.0) - ax1) / hn);
    let fmax = f0 * (harm + 1) as f32;
    let fx = |f: f32| ax0 + (ax1 - ax0) * f / fmax;
    let (ty0, ty1) = (y + 32.0, y + 66.0);
    let (by0, by1) = (y + 80.0, y + h - 24.0);
    label.put(
        b,
        s,
        m,
        (x + 8.0, y + 16.0),
        w - 130.0,
        Align2::LEFT_CENTER,
        Src::Key("face.purus.notches"),
    );
    let scale = mono(11.0, p.g_dim);
    scale.put(
        b,
        s,
        m,
        (ax0 - 6.0, ty0 + 4.0),
        30.0,
        Align2::RIGHT_CENTER,
        Src::Str("0"),
    );
    scale.put(
        b,
        s,
        m,
        (ax0 - 6.0, ty1 + 4.0),
        30.0,
        Align2::RIGHT_CENTER,
        Src::Str("\u{2212}40"),
    );
    let (gx0, gx1) = (m.p(ax0, 0.0).x, m.p(ax1, 0.0).x);
    for yy in [ty0, ty1, by1] {
        b.hline(gx0, gx1, m.p(0.0, yy).y, k, p.grid);
    }
    // The comb: the notches summed, sampled finely and at every harmonic's centre.
    let comb = |f: f32| {
        if on {
            (1..=harm)
                .map(|n| notch_db(f, n as f32 * f0, width, depth))
                .sum::<f32>()
        } else {
            0.0
        }
    };
    let lane = |db: f32| ty0 + (ty1 - ty0) * (-db).clamp(0.0, 40.0) / 40.0;
    const STEPS: usize = 600;
    let mut pts: Vec<Pos2> = Vec::with_capacity(STEPS + 1 + harm);
    let mut next = 1;
    let mut prev = -1.0f32;
    for i in 0..=STEPS {
        let f = fmax * i as f32 / STEPS as f32;
        // Each notch's centre between the last sample and this one (its whole depth).
        while next <= harm && next as f32 * f0 < f {
            let c = next as f32 * f0;
            if c > prev {
                pts.push(m.p(fx(c), lane(comb(c))));
            }
            next += 1;
        }
        pts.push(m.p(fx(f), lane(comb(f))));
        prev = f;
    }
    b.polyline(&pts, 1.4 * k, p.g_ink);
    // The harmonics as heard.
    for n in 1..=harm {
        let lv = now.pic.level[n - 1];
        let top = by0 + (by1 - by0) * ((-20.0 - lv) / 60.0).clamp(0.0, 1.0);
        if top >= by1 - 0.5 {
            continue;
        }
        let xx = fx(n as f32 * f0);
        b.segment(m.p(xx, by1), m.p(xx, top), 3.0 * k, p.yel, false);
        b.circle(m.p(xx, top), 2.6 * k, Fill::Solid(p.yel_hi));
    }
    // Their numbers, as many as have room.
    let spacing = (ax1 - ax0) / (harm + 1) as f32;
    let widest = text_w(&ctx, s, m, &scale, Src::Str(&format!("\u{d7}{harm}"))) + 4.0;
    let stride = ((widest / spacing.max(1.0)).ceil() as usize).max(1);
    let mut word = String::with_capacity(4);
    for n in (1..=harm).filter(|n| (n - 1) % stride == 0) {
        word.clear();
        word.push('\u{d7}');
        word.push_str(&n.to_string());
        scale.put(
            b,
            s,
            m,
            (fx(n as f32 * f0), y + h - 8.0),
            spacing * stride as f32,
            Align2::CENTER_CENTER,
            Src::Str(&word),
        );
    }
    label.put(
        b,
        s,
        m,
        (x + 8.0, by0 + 10.0),
        heard_w + 4.0,
        Align2::LEFT_CENTER,
        Src::Key("face.purus.as"),
    );
    label.put(
        b,
        s,
        m,
        (x + 8.0, by0 + 24.0),
        heard_w + 4.0,
        Align2::LEFT_CENTER,
        Src::Key("face.purus.heard"),
    );
    magnifier(
        b,
        s,
        m,
        p,
        (mx, y, h),
        (f0, width, depth),
        (ax1 - ax0) / fmax,
    );
}

/// The first notch magnified (±8 Hz round the fundamental) in its box at board `mx`: the
/// notch's curve, its width a bracket at −3 dB, its width and depth in words, and the zoom
/// against the comb's scale (`per_hz`, board points a hertz there).
fn magnifier(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &PurusInk,
    (mx, y, h): (f32, f32, f32),
    (f0, width, depth): (f32, f32, f32),
    per_hz: f32,
) {
    let k = m.k;
    let r = m.r(mx, y + 8.0, 108.0, h - 16.0);
    b.rrect(r, 4.0 * k, Fill::Solid(mix(p.glass, BLACK, 0.5)));
    b.rrect_stroke(r, 4.0 * k, 0.8 * k, p.g_dim);
    let (zx0, zx1, zy0, zy1) = (mx + 10.0, mx + 98.0, y + 34.0, y + h - 44.0);
    let zoom = ((zx1 - zx0) / 16.0) / per_hz.max(1e-3);
    let head = format!("{f0:.0} Hz \u{d7}{zoom:.0}");
    mono(11.0, p.g_dim).put(
        b,
        s,
        m,
        (mx + 54.0, y + 22.0),
        100.0,
        Align2::CENTER_CENTER,
        Src::Str(&head),
    );
    let mut pts = [Pos2::ZERO; 81];
    for (i, q) in pts.iter_mut().enumerate() {
        let f = f0 - 8.0 + 16.0 * i as f32 / 80.0;
        let db = (-notch_db(f, f0, width, depth)).clamp(0.0, 40.0);
        *q = m.p(
            zx0 + (zx1 - zx0) * i as f32 / 80.0,
            zy0 + (zy1 - zy0) * db / 40.0,
        );
    }
    b.polyline(&pts, 1.6 * k, p.g_ink);
    let hw = ((zx1 - zx0) * (width * 0.5) / 16.0).min((zx1 - zx0) * 0.5);
    let cx = (zx0 + zx1) * 0.5;
    let y3 = zy0 + (zy1 - zy0) * 3.0 / 40.0;
    b.hline(
        m.p(cx - hw, 0.0).x,
        m.p(cx + hw, 0.0).x,
        m.p(0.0, y3).y,
        1.4 * k,
        p.blue_hi,
    );
    for ex in [cx - hw, cx + hw] {
        b.vline(
            m.p(ex, 0.0).x,
            m.p(0.0, y3 - 4.0).y,
            m.p(0.0, y3 + 4.0).y,
            1.2 * k,
            p.blue_hi,
        );
    }
    let note = sans(11.0, p.blue_hi);
    let wtxt = crate::i18n::tf("face.purus.width", &[("hz", &format!("{width:.1}"))]);
    let dtxt = crate::i18n::tf("face.purus.depth", &[("db", &format!("{depth:.0}"))]);
    note.put(
        b,
        s,
        m,
        (cx, zy1 + 16.0),
        104.0,
        Align2::CENTER_CENTER,
        Src::Str(&wtxt),
    );
    note.put(
        b,
        s,
        m,
        (cx, zy1 + 30.0),
        104.0,
        Align2::CENTER_CENTER,
        Src::Str(&dtxt),
    );
}

/// The clicks' picture (the board's `click_picture`) at board `(x, y, w, h)`: the last six
/// seconds as heard (each column's loudest row, mirrored), the clicks rebuilt on their lane
/// under it, and at the right the loupe: how a click is rebuilt from the music around it.
pub(super) fn clicks(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &PurusInk,
    (x, y, w, h): (f32, f32, f32, f32),
    now: &Now<'_>,
) {
    let k = m.k;
    glass(b, m, p, (x, y, w, h));
    let on = now.on("con");
    let lw = w - 190.0;
    let label = cond(11.0, p.g_dim, 0.08);
    label.put(
        b,
        s,
        m,
        (x + 10.0, y + 18.0),
        lw - 20.0,
        Align2::LEFT_CENTER,
        Src::Key("face.purus.last_six"),
    );
    let mid = y + 62.0;
    let colw = (lw - 20.0) / COLS as f32;
    let first = COLS.saturating_sub(now.pic.cols.len());
    let fill = with_alpha(
        if on {
            p.warm
        } else {
            mix(p.warm, p.glass, 0.45)
        },
        0.85,
    );
    for (i, col) in now.pic.cols.iter().enumerate() {
        let loud = f32::from(col.heard.iter().copied().max().unwrap_or(0)) / 255.0;
        let a = ((loud - 0.25) / 0.75).clamp(0.0, 1.0);
        if a < 0.02 {
            continue;
        }
        let cx = x + 10.0 + (first + i) as f32 * colw;
        b.rect(
            Rect::from_min_max(
                m.p(cx, mid - 30.0 * a),
                m.p(cx + colw + 0.3, mid + 30.0 * a),
            ),
            Fill::Solid(fill),
        );
    }
    // The lane of the clicks rebuilt: a tick for each column that rebuilt one.
    let ly = y + h - 34.0;
    let lane = m.r(x + 10.0, ly, lw - 20.0, 18.0);
    b.rrect(lane, 3.0 * k, Fill::Solid(mix(p.glass, BLACK, 0.5)));
    b.rrect_stroke(lane, 3.0 * k, k, p.grid);
    for (i, col) in now.pic.cols.iter().enumerate() {
        if col.clicks == 0 {
            continue;
        }
        let cx = x + 10.0 + (first + i) as f32 * colw + colw * 0.5;
        b.vline(
            m.p(cx, 0.0).x,
            m.p(0.0, ly + 3.0).y,
            m.p(0.0, ly + 15.0).y,
            1.6 * k,
            p.blue_hi,
        );
    }
    label.put(
        b,
        s,
        m,
        (x + 18.0, ly + 13.0),
        lw - 36.0,
        Align2::LEFT_CENTER,
        Src::Key("purus.d.clicks"),
    );
    let foot = sans(11.0, p.g_dim);
    foot.put(
        b,
        s,
        m,
        (x + 10.0, y + h - 6.0),
        lw * 0.6,
        Align2::LEFT_CENTER,
        Src::Key("purus.d.ago"),
    );
    foot.put(
        b,
        s,
        m,
        (x + lw - 10.0, y + h - 6.0),
        lw * 0.3,
        Align2::RIGHT_CENTER,
        Src::Key("purus.d.now"),
    );
    loupe(b, s, m, p, (x + w - 96.0, y + h * 0.5 - 14.0), y + h);
}

/// The loupe at board `(cx, cy)`: a wave with a click in it and the rebuilt part in the
/// repair's light blue, in a lens with its handle; its two lines of words above `bottom`.
fn loupe(b: &mut Brush, s: &Style, m: &Map, p: &PurusInk, (cx, cy): (f32, f32), bottom: f32) {
    let k = m.k;
    let r = 50.0;
    let c = m.p(cx, cy);
    let ring = mix(p.knob, p.edge, 0.15);
    b.segment(
        m.p(cx + r * 0.72, cy + r * 0.72),
        m.p(cx + r * 1.12, cy + r * 1.12),
        9.0 * k,
        ring,
        true,
    );
    b.circle(c, (r + 4.0) * k, Fill::Solid(ring));
    b.circle(c, r * k, Fill::Solid(mix(p.glass, BLACK, 0.5)));
    b.circle_stroke(c, r * k, 2.0 * k, mix(p.plate1, WHITE, 0.2));
    let mut wave = [Pos2::ZERO; 61];
    let mut kept = [Pos2::ZERO; 12];
    for (i, q) in wave.iter_mut().enumerate() {
        let u = i as f32 / 60.0;
        let xx = cx - r * 0.8 + 1.6 * r * u;
        let yy = cy + r * 0.38 * math::sin(u * std::f32::consts::TAU * 1.5);
        if (25..37).contains(&i) {
            kept[i - 25] = m.p(xx, yy);
        }
        let spike = if u > 0.44 && u < 0.56 {
            -r * 0.6 * math::exp(-((u - 0.5) / 0.02) * ((u - 0.5) / 0.02))
        } else {
            0.0
        };
        *q = m.p(xx, yy + spike);
    }
    b.polyline(&wave, 1.6 * k, mix(p.warm, p.glass, 0.2));
    b.polyline(&kept, 2.4 * k, p.blue_hi);
    let words = sans(11.0, p.g_dim);
    words.put(
        b,
        s,
        m,
        (cx, bottom - 20.0),
        180.0,
        Align2::CENTER_CENTER,
        Src::Key("face.purus.loupe1"),
    );
    words.put(
        b,
        s,
        m,
        (cx, bottom - 6.0),
        180.0,
        Align2::CENTER_CENTER,
        Src::Key("face.purus.loupe2"),
    );
}

/// The room's picture (the board's `room_picture`) at board `(x, y, w, h)`: the tail
/// before (as the room decays now) and after (the Reduction set taken off past the early
/// part: solid when the module is on, dashed for what switching it on would do), the early
/// part kept shaded. Returns where its 0 … −60 dB span lies (the tail's drag reads it).
pub(super) fn room(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &PurusInk,
    (x, y, w, h): (f32, f32, f32, f32),
    now: &Now<'_>,
) -> TailGeom {
    let k = m.k;
    glass(b, m, p, (x, y, w, h));
    let ctx = b.ctx().clone();
    let on = now.on("von");
    let title = cond(11.0, p.g_dim, 0.08);
    let title_w = text_w(&ctx, s, m, &title, Src::Key("purus.d.tail"));
    title.put(
        b,
        s,
        m,
        (x + 10.0, y + 18.0),
        title_w + 4.0,
        Align2::LEFT_CENTER,
        Src::Key("purus.d.tail"),
    );
    let wraps = tail_wraps(&ctx, s, m, w);
    let (px0, px1, py0, py1) = (
        x + 44.0,
        x + w - 12.0,
        y + tail_top(&ctx, s, m, w),
        y + h - 26.0,
    );
    const TMAX: f32 = TAIL_S;
    let tx = |t: f32| px0 + (px1 - px0) * t / TMAX;
    let dy = |db: f32| py0 + (py1 - py0) * (-db) / 66.0;
    let scale = mono(11.0, p.g_dim);
    for (db, word) in [
        (0.0, "0"),
        (-20.0, "\u{2212}20"),
        (-40.0, "\u{2212}40"),
        (-60.0, "\u{2212}60"),
    ] {
        b.hline(
            m.p(px0, 0.0).x,
            m.p(px1, 0.0).x,
            m.p(0.0, dy(db)).y,
            k,
            p.grid,
        );
        scale.put(
            b,
            s,
            m,
            (px0 - 6.0, dy(db) + 4.0),
            34.0,
            Align2::RIGHT_CENTER,
            Src::Str(word),
        );
    }
    for (t, word, align) in [
        (0.4, "0.4 s", Align2::CENTER_CENTER),
        (0.8, "0.8 s", Align2::CENTER_CENTER),
        (1.2, "1.2 s", Align2::RIGHT_CENTER),
    ] {
        scale.put(b, s, m, (tx(t), y + h - 8.0), 50.0, align, Src::Str(word));
    }
    let keep = (now.spec.get("vkeep") / 1_000.0).clamp(0.0, TMAX);
    b.rect(
        Rect::from_min_max(m.p(px0, py0), m.p(tx(keep), py1)),
        Fill::Solid(with_alpha(p.blue, 0.18)),
    );
    b.dashed(
        &[m.p(tx(keep), py0), m.p(tx(keep), py1)],
        k,
        p.blue_hi,
        2.0 * k,
        2.0 * k,
    );
    let t60 = if now.seen && now.pic.decay > 0.0 {
        now.pic.decay
    } else {
        now.spec.get("vt60")
    };
    let amount = now.spec.get("vamount");
    let mut before = [Pos2::ZERO; 121];
    let mut after = [Pos2::ZERO; 121];
    for (i, (bq, aq)) in before.iter_mut().zip(after.iter_mut()).enumerate() {
        let t = i as f32 / 100.0;
        *bq = m.p(tx(t), dy(tail_db(t, t60, 0.0, keep)));
        *aq = m.p(tx(t), dy(tail_db(t, t60, amount, keep)));
    }
    let white = mix(WHITE, BLACK, 0.05);
    b.polyline(&before, 1.6 * k, white);
    if on {
        b.polyline(&after, 2.2 * k, with_alpha(p.tail_after, 0.9));
    } else {
        b.dashed(&after, 2.0 * k, p.tail_after, 6.0 * k, 4.0 * k);
    }
    // The legend: before, after (or when on), early kept.
    // From where the board starts it, or nearer the title where a language's words need
    // the room (never over the title); on a row of its own under the title where even
    // that leaves it no room.
    let words = sans(11.0, p.g_ink);
    let keys = [
        TAIL_LEGEND[0],
        TAIL_LEGEND[if on { 1 } else { 2 }],
        TAIL_LEGEND[3],
    ];
    let total: f32 = keys
        .iter()
        .map(|key| 18.0 + text_w(&ctx, s, m, &words, Src::Key(key)))
        .sum::<f32>()
        + 9.0 * (keys.len() - 1) as f32;
    let (mut lx, ly) = if wraps {
        (x + 10.0, y + 18.0 + 19.0)
    } else {
        (
            (x + w - 10.0 - total)
                .min(x + 122.0)
                .max(x + 10.0 + title_w + 10.0),
            y + 18.0,
        )
    };
    for (i, key) in keys.into_iter().enumerate() {
        match i {
            0 => b.hline(
                m.p(lx, 0.0).x,
                m.p(lx + 14.0, 0.0).x,
                m.p(0.0, ly - 4.0).y,
                2.0 * k,
                white,
            ),
            1 if on => b.hline(
                m.p(lx, 0.0).x,
                m.p(lx + 14.0, 0.0).x,
                m.p(0.0, ly - 4.0).y,
                2.0 * k,
                p.tail_after,
            ),
            1 => b.dashed(
                &[m.p(lx, ly - 4.0), m.p(lx + 14.0, ly - 4.0)],
                2.0 * k,
                p.tail_after,
                4.0 * k,
                3.0 * k,
            ),
            _ => b.rrect(
                m.r(lx, ly - 9.0, 14.0, 10.0),
                2.0 * k,
                Fill::Solid(with_alpha(p.blue, 0.5)),
            ),
        }
        let tw = text_w(&ctx, s, m, &words, Src::Key(key));
        words.put(
            b,
            s,
            m,
            (lx + 18.0, ly),
            tw + 4.0,
            Align2::LEFT_CENTER,
            Src::Key(key),
        );
        lx += 18.0 + tw + 9.0;
    }
    let db = format!("{amount:.1}");
    let note = crate::i18n::tf(
        if on {
            "purus.d.room_cut"
        } else {
            "face.purus.would"
        },
        &[("db", &db)],
    );
    // On a patch of the glass: where a larger text size runs it over the curves, it stays
    // clear of them.
    let note_words = sans(11.0, p.tail_after);
    let note_w = text_w(&ctx, s, m, &note_words, Src::Str(&note)).min(px1 - px0 - 8.0);
    b.rrect(
        m.r(px1 - 8.0 - note_w, dy(-24.0) - 8.0, note_w + 8.0, 16.0),
        3.0 * k,
        Fill::Solid(with_alpha(p.glass, 0.92)),
    );
    note_words.put(
        b,
        s,
        m,
        (px1 - 4.0, dy(-24.0)),
        px1 - px0 - 8.0,
        Align2::RIGHT_CENTER,
        Src::Str(&note),
    );
    tail_geom(&ctx, s, m, (x, y, w, h))
}
