//! The chain's two ends as objects on the rug (round 49, ADR 0190; an option, off by
//! default): two small sisters of the head. The gate, the input and the input's meter live
//! in the In unit; the mix, the output and the output's meter in the Out unit; the head's
//! panel keeps what belongs to neither end, between two wings of woven cloth. Every control
//! is in one place only.

use super::super::controls::Pill;
use super::super::host::FxHost;
use super::amp::{c, metal, screw, word, Map, Type, PANEL_H, PANEL_TOP};
use super::panel::{self, END_KNOB};
use crate::kit::color::with_alpha;
use crate::kit::skin::fragor_head::{self as pal, Head, Panel};
use crate::kit::skin::textures::{self, Tile};
use crate::kit::text::Src;
use crate::kit::{with_brush, Brush, Fill, Style};
use egui::{pos2, vec2, Align2, Pos2, Rect};
use std::fmt::Write as _;

/// A unit's left edge (In, Out), top, width and height, board points.
const LEFT: [f32; 2] = [46.0, 986.0];
const TOP: f32 = 412.0;
const W: f32 = 108.0;
const H: f32 = 318.0;
/// Where the pedals stand between the units, and the strip they show in when scrolled.
pub(super) const PEDALS: (f32, f32) = (172.0, 968.0);
pub(super) const INNER: (f32, f32) = (LEFT[0] + W + 6.0, LEFT[1] - 6.0);

/// The units' jacks, on their tops.
pub(super) fn jacks(m: &Map) -> [Pos2; 2] {
    LEFT.map(|x| m.p(x + W * 0.5, TOP))
}

/// Unit `i`'s case (0: In, 1: Out).
pub(super) fn rect(m: &Map, i: usize) -> Rect {
    m.r(LEFT[i], TOP, W, H)
}

/// The head's two cloth wings beside the narrower panel, on the panel's strip (round 51:
/// 104 pt tall, as the open panel).
pub(super) fn wings(b: &mut Brush, m: &Map, head: &Head) {
    let key = ("fragor-wings", m.id(), head as *const Head as usize);
    super::retain::retained(b, key, |b| wings_geometry(b, m, head));
}

fn wings_geometry(b: &mut Brush, m: &Map, head: &Head) {
    let (top, h) = (PANEL_TOP, PANEL_H);
    for x in [36.0f32, 912.0] {
        b.rrect(m.r(x, top, 192., h), m.l(8.0), Fill::Solid(c(pal::CLOTH)));
        let warp = with_alpha(c(pal::CLOTH_WARP), 0.42);
        for i in 0..31 {
            let at = m.p(x + 6.0 + 6.0 * i as f32, 0.).x;
            b.vline(
                at,
                m.p(0., top + 5.).y,
                m.p(0., top + h - 5.).y,
                m.l(2.2),
                warp,
            );
        }
        let weft = with_alpha(c(pal::CLOTH_WEFT), 0.26);
        // A thread every 6 pt from 7 pt down to 7 pt above the foot.
        let rows = ((h - 14.0) / 6.0) as usize + 1;
        for j in 0..rows {
            let y = top + 7.0 + 6.0 * j as f32;
            b.dashed(
                &[m.p(x + 4., y), m.p(x + 188., y)],
                m.l(1.4),
                weft,
                m.l(4.0),
                m.l(2.0),
            );
        }
        b.rrect_stroke(
            m.r(x + 0.5, top + 0.5, 191., h - 1.),
            m.l(8.0),
            m.l(1.2),
            with_alpha(c(head.pipe), 0.7),
        );
    }
}

/// A unit's shadow, covering and piping.
fn covering(b: &mut Brush, m: &Map, r: Rect, head: &Head, dark: bool) {
    b.rrect_soft(
        r.translate(vec2(0.0, m.l(7.0))),
        m.l(12.0),
        Fill::Solid(with_alpha(c(pal::BLACK), if dark { 0.5 } else { 0.34 })),
        m.l(9.0),
    );
    b.rrect(r, m.l(12.0), Fill::V(c(head.tolex[0]), c(head.tolex[1])));
    textures::lay_rounded(
        b,
        r,
        m.l(12.0),
        Tile::Tolex,
        c(head.grain),
        super::amp::GRAIN,
    );
    b.rrect_stroke(r.shrink(m.l(5.0)), m.l(8.0), m.l(1.6), c(head.pipe));
}

/// The two units' cases: covering, piping, faceplate, word and jack. (Their knobs and
/// meters are [`controls`].)
pub(super) fn cases(b: &mut Brush, m: &Map, head: &Head, panel: &Panel, dark: bool) {
    for (i, key) in ["face.fragor.end.in", "face.fragor.end.out"]
        .into_iter()
        .enumerate()
    {
        let x = LEFT[i];
        let r = rect(m, i);
        let rk = ("fragor-end", i, m.id(), head as *const Head as usize, dark);
        super::retain::retained(b, rk, |b| covering(b, m, r, head, dark));
        let plate = r.shrink(m.l(10.0));
        metal(b, m, plate, 5.0, panel);
        let ink = c(panel.ink);
        let cx = x + W * 0.5;
        word(
            b,
            m,
            m.p(cx, TOP + 27.),
            Align2::CENTER_CENTER,
            Src::Key(key),
            18.0,
            Type::Legend,
            ink,
            true,
        );
        let px = b.px();
        b.hline(
            plate.left() + m.l(4.0),
            plate.right() - m.l(4.0),
            m.p(0., TOP + 42.).y,
            px,
            with_alpha(ink, 0.55),
        );
        for sx in [plate.left() + m.l(6.0), plate.right() - m.l(6.0)] {
            for sy in [plate.top() + m.l(6.0), plate.bottom() - m.l(6.0)] {
                screw(b, m, pos2(sx, sy), 2.4);
            }
        }
        let jack = m.r(cx - 12., TOP - 3., 24., 9.);
        b.rrect(
            jack,
            m.l(2.0),
            Fill::V(c(pal::CHROME_TOP), c(pal::CHROME_BOTTOM)),
        );
        b.rrect_stroke(jack, m.l(2.0), m.l(0.8), c(pal::CHROME_EDGE));
    }
}

/// A small moving-needle meter, −60 … 0 dBFS, on a cream face, its left top at board
/// (`x`, `y`).
fn needle(b: &mut Brush, m: &Map, x: f32, y: f32, db: f32) {
    b.rrect(
        m.r(x, y, 80., 52.),
        m.l(6.0),
        Fill::Solid(c(pal::METER_CASE)),
    );
    b.rrect(
        m.r(x + 3., y + 3., 74., 46.),
        m.l(4.0),
        Fill::V(c(pal::METER_FACE_TOP), c(pal::METER_FACE)),
    );
    let pivot = (x + 40.0, y + 47.0);
    let at = |share: f32, rad: f32| {
        let a = (-138.0 + 96.0 * share).to_radians();
        let d = egui::Vec2::angled(a);
        m.p(pivot.0 + rad * d.x, pivot.1 + rad * d.y)
    };
    let ink = c(pal::METER_INK);
    let arc: [Pos2; 25] = std::array::from_fn(|i| at(i as f32 / 24.0, 33.0));
    b.polyline(&arc, m.l(1.2), ink);
    let hot: [Pos2; 7] = std::array::from_fn(|i| at(0.85 + 0.15 * i as f32 / 6.0, 35.5));
    b.polyline(&hot, m.l(3.0), c(pal::METER_HOT));
    for i in 0..7 {
        let share = i as f32 / 6.0;
        b.segment(at(share, 29.0), at(share, 33.0), m.l(1.0), ink, false);
    }
    for (label, lx, align) in [
        ("\u{2212}60", x + 7.0, Align2::LEFT_CENTER),
        ("0", x + 73.0, Align2::RIGHT_CENTER),
    ] {
        word(
            b,
            m,
            m.p(lx, y + 41.),
            align,
            Src::Str(label),
            11.0,
            Type::Digits,
            ink,
            false,
        );
    }
    let share = ((db + 60.0) / 60.0).clamp(0.0, 1.0);
    b.segment(m.p(pivot.0, pivot.1), at(share, 36.0), m.l(1.6), ink, true);
    b.circle(m.p(pivot.0, pivot.1), m.l(4.0), Fill::Solid(ink));
    b.polygon(
        &[
            m.p(x + 8., y + 5.),
            m.p(x + 30., y + 5.),
            m.p(x + 14., y + 26.),
            m.p(x + 8., y + 26.),
        ],
        with_alpha(c(pal::WHITE), 0.18),
    );
}

thread_local! {
    static FMT: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
}

/// The two units' knobs, meters and readings.
pub(super) fn controls(
    ui: &mut egui::Ui,
    s: &Style,
    host: &mut dyn FxHost,
    m: &Map,
    panel: &Panel,
    meters: [f32; 2],
) {
    let ps = panel::panel_style(s, panel);
    let ink = c(panel.ink);
    for (i, db) in meters.into_iter().enumerate() {
        let cx = LEFT[i] + W * 0.5;
        with_brush(ui.painter(), |b| {
            needle(b, m, cx - 40.0, TOP + 220.0, db);
            FMT.with(|f| {
                let mut f = f.borrow_mut();
                f.clear();
                if db > -60.0 {
                    // A true minus (U+2212), never a hyphen (round 51).
                    let r = (db * 10.0).round() / 10.0;
                    if r < 0.0 {
                        f.push('\u{2212}');
                    }
                    let _ = write!(f, "{:.1} dBFS", r.abs());
                } else {
                    f.push_str("– dBFS");
                }
                word(
                    b,
                    m,
                    m.p(cx, TOP + 288.),
                    Align2::CENTER_CENTER,
                    Src::Str(&f),
                    // 12 pt, so «dBFS», a size down, is 11.
                    12.0,
                    Type::Digits,
                    ink,
                    false,
                );
            });
        });
    }
    let gate: Pill<'_> = &super::gate_pill;
    let pct: Pill<'_> = &super::pct_unit;
    let db: Pill<'_> = &super::db_unit;
    for (key, i, top, format) in [
        ("gate", 0, TOP + 48.0, Some(gate)),
        ("in", 0, TOP + 130.0, Some(db)),
        ("mix", 1, TOP + 48.0, Some(pct)),
        ("out", 1, TOP + 130.0, Some(db)),
    ] {
        let at = (LEFT[i] + W * 0.5, top);
        panel::knob(ui, &ps, host, m, key, at, END_KNOB, format);
    }
}
