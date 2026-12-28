//! The position (ADR 0052; round 39, `dir-a`'s phase B): bar.beat large and thin (the clock
//! role, ExtraLight 30, ink 1), the ticks after it (15 Light, ink 3) on the same baseline,
//! no well; and beside them, full, the time (12, ink 2) over "bar · beat" (9 Medium, ink
//! 3). Compact, the time leaves. While recording the numbers turn record red and the take's
//! time takes the time's place. In pattern mode the clock counts from the pattern's start,
//! as FL's does, and its caption is lit in the accent.

use super::paint::{self as p, ink1, ink2, ink3};
use super::Style;
use crate::app::CantusApp;
use crate::i18n::t;
use crate::kit::hint::{self, Caps};
use crate::kit::text::{self, Role, Text};
use crate::kit::{with_brush, Brush};
use crate::views;
use crate::views::owner_look::ClockFace;
use cantus_core::{Ticks, TimeSignature};
use egui::{Align2, Color32, Id, Pos2, Rect, Sense, Ui};
use std::cell::RefCell;
use std::fmt::Write as _;

thread_local! {
    /// The clock's texts, rebuilt in place each frame (no allocation once grown).
    static CLOCK: RefCell<(String, String, String, String)> = RefCell::new((
        String::with_capacity(12),
        String::with_capacity(12),
        String::with_capacity(16),
        String::with_capacity(24),
    ));
}

/// The ticks' size and the time's, at 100 %.
const TICKS_PX: f32 = 15.0;
const TIME_PX: f32 = 12.0;

/// The digits of the beat and of the tick in `metre`: 10 beats or more take two, a beat of
/// 1 000 ticks or more (a half note) takes four.
fn digits(metre: TimeSignature) -> (usize, usize) {
    let beat = if metre.numerator >= 10 { 2 } else { 1 };
    let tick = if metre.ticks_per_beat().0 > 1_000 {
        4
    } else {
        3
    };
    (beat, tick)
}

/// How many digits the bar takes: the song's last bar and eight more, or the playhead's
/// bar past that; at least two.
pub fn bar_digits(app: &CantusApp) -> usize {
    let project = app.project();
    let now = crate::views::bars::bbt(project, app.engine.position()).0;
    let end = (crate::views::bars::bbt(project, project.content_end()).0 + 8).max(now);
    let mut n = end.max(10);
    let mut d = 0;
    while n > 0 {
        n /= 10;
        d += 1;
    }
    d
}

/// The widest position `metre` can show with `bars` bar digits, as bar.beat and .ticks
/// templates of eights.
fn template(metre: TimeSignature, bars: usize) -> (&'static str, &'static str) {
    const ONE: [&str; 5] = ["88.8", "888.8", "8888.8", "88888.8", "888888.8"];
    const TWO: [&str; 5] = ["88.88", "888.88", "8888.88", "88888.88", "888888.88"];
    let (beat, tick) = digits(metre);
    let i = bars.clamp(2, 6) - 2;
    (
        if beat == 1 { ONE[i] } else { TWO[i] },
        if tick == 3 { ".888" } else { ".8888" },
    )
}
/// The widths of bar.beat and of the ticks in `metre`.
fn digit_widths(ctx: &egui::Context, s: &Style, metre: TimeSignature, bars: usize) -> (f32, f32) {
    let (big, small) = template(metre, bars);
    let bw = text::measure(ctx, &Text::new(big, Role::Display, s.t.text), s.tk()).x;
    (
        bw + 1.0 * s.k,
        p::measure(ctx, small, Role::Hero, TICKS_PX, s),
    )
}

/// The time's column: the widest of the time, its legend and a take's time.
fn side_w(ctx: &egui::Context, s: &Style) -> f32 {
    p::measure(ctx, "88:88.88", Role::Body, TIME_PX, s)
        .max(p::measure_key(
            ctx,
            "topbar.time_caption",
            Role::Micro,
            LEGEND_PX,
            s,
        ))
        .max(p::measure(ctx, "888:88.8", Role::Label, 11.0, s) + 13.0 * s.k)
}

/// The glass's padding each side, at 100 % (round 44: the position in a glass, FL's LCD).
const GLASS_PAD: f32 = 5.0;

/// The legends' size: a superscript in the glass, under the time.
const LEGEND_PX: f32 = 6.5;

/// The foot of the glass's legend, points from the bar's top at 100 %.
const LEGEND_FOOT: f32 = 10.5;

/// r51:theme — the clear glass kept over and under the position's figures, at 100 %.
const CLEAR: f32 = 3.0;

/// r51:theme — how figures `tall` points high stand between the legend's foot (`over`) and
/// the glass's (`under`): how much smaller they are set to keep `clear` on both sides (1 when
/// they fit), and where their foot is — centred, on a whole pixel, never in the clear band.
fn stand(over: f32, under: f32, tall: f32, clear: f32, ppp: f32) -> (f32, f32) {
    let scale = ((under - over - 2.0 * clear) / tall.max(1e-3)).clamp(0.1, 1.0);
    let foot = 0.5 * (over + under + tall * scale);
    let lowest = ((under - clear) * ppp + 1e-2).floor();
    (scale, (foot * ppp).round().min(lowest) / ppp)
}

/// Figures `w` between `x0` and `x1` with the foot of their ink at `foot`, in `role` at `tk`.
#[allow(clippy::too_many_arguments)]
fn figures(
    b: &mut Brush,
    (x0, x1): (f32, f32),
    foot: f32,
    w: &str,
    (role, tk): (Role, f32),
    ink: Color32,
    right: bool,
) {
    let (_, under, line) = text::figures_ink(b.ctx(), role, tk);
    let top = foot - under;
    let r = Rect::from_min_max(Pos2::new(x0, top), Pos2::new(x1, top + line));
    let align = if right {
        Align2::RIGHT_TOP
    } else {
        Align2::LEFT_TOP
    };
    let _ = text::paint(b, r, &Text::new(w, role, ink).align(align), tk);
}

/// The glass's inner width: the position's, or its legend's where that is wider.
fn glass_inner(ctx: &egui::Context, s: &Style, bw: f32, tw: f32) -> f32 {
    (bw + tw + 2.0 * s.k).max(p::measure_key(
        ctx,
        "topbar.clock_caption",
        Role::Micro,
        LEGEND_PX,
        s,
    ))
}

/// The clock's widths: compact (the position's glass) and full (the time beside it).
pub fn widths(ctx: &egui::Context, s: &Style, metre: TimeSignature, bars: usize) -> (f32, f32) {
    let (bw, tw) = digit_widths(ctx, s, metre, bars);
    let compact = glass_inner(ctx, s, bw, tw) + 2.0 * GLASS_PAD * s.k;
    (compact, compact + 6.0 * s.k + side_w(ctx, s) + 2.0 * s.k)
}

/// [`widths`]' full width (the property tests' older name).
pub fn width(ctx: &egui::Context, s: &Style, metre: TimeSignature, bars: usize) -> f32 {
    widths(ctx, s, metre, bars).1
}

/// The role a reading is painted in: `role` when `text` fits `width`, else `smaller` — a
/// reading longer than the clock was sized for (bar 1 000 on, 100 minutes on) steps down a
/// size and is never cut.
pub(crate) fn fitting(
    ctx: &egui::Context,
    s: &Style,
    text: &str,
    width: f32,
    role: Role,
    smaller: Role,
) -> Role {
    if text::measure(ctx, &Text::new(text, role, s.t.text), s.tk()).x <= width {
        role
    } else {
        smaller
    }
}

/// The words' box for a baseline at `base` (points from the bar's top) in a face `px` high:
/// the box's bottom a quarter of the size under the baseline.
fn on_baseline(r: Rect, x0: f32, x1: f32, base: f32, px: f32, s: &Style) -> Rect {
    let bottom = r.center().y - 22.0 * s.k + (base + px * 0.26) * s.k;
    Rect::from_min_max(
        Pos2::new(x0, bottom - px * 1.4 * s.k),
        Pos2::new(x1, bottom),
    )
}

pub fn show(app: &mut CantusApp, ui: &mut Ui, r: Rect, s: &Style, compact: bool) {
    let k = s.k;
    let widest = crate::views::bars::widest_metre(app.project());
    let (bw, tw) = digit_widths(ui.ctx(), s, widest, bar_digits(app));
    let (_, tick_digits) = digits(widest);
    let at = app.engine.position();
    let mut pos = at;
    // Pattern mode counts from the pattern's start.
    let pattern = app.project().pattern_mode;
    let region_start = pattern
        .then(|| app.topbar.pattern.region().map(|r| r.start))
        .flatten();
    if let Some(r) = region_start {
        pos = (pos - r).max(Ticks::ZERO);
    }
    // Through the metre changes and the tempo map (ADR 0060); pattern mode counts its own
    // bars in the song's first metre.
    let ts = if pattern {
        app.project().time_signature
    } else {
        crate::views::bars::map(app.project()).signature_at(pos)
    };
    let (bar, beat, tick) = if pattern {
        ts.bbt(pos)
    } else {
        crate::views::bars::bbt(app.project(), pos)
    };
    let secs = clock_seconds(app.project(), at, region_start);
    let resp = ui.interact(r, Id::new("toolbar-clock"), Sense::hover());
    let recording = app.is_recording() || app.rec.pass.is_some();
    let taking = app.rec.pass.is_some() || app.rec.dropped > 0;
    CLOCK.with(|c| {
        let mut c = c.borrow_mut();
        let (big, small, clock, hint_name) = &mut *c;
        big.clear();
        let _ = write!(big, "{bar}.{beat}");
        small.clear();
        let _ = write!(small, ".{tick:0tick_digits$}");
        clock.clear();
        let _ = write!(clock, "{}:{:05.2}", (secs / 60.0) as i64, secs % 60.0);
        if resp.hovered() {
            hint_name.clear();
            hint_name.push_str(&t("transport.position"));
            hint::set_text(ui.ctx(), hint_name, clock, Caps::NONE);
        }
        with_brush(ui.painter(), |b| {
            b.register(r, "clock", views::hint::PANEL_TOKENS, &[]);
            // Round 44 (the owner, after FL's LCD; "los 3, configurable"): the position in a
            // sunken glass, its legend a superscript inside over the ticks; its digits in the
            // face chosen on Appearance — the readout's gold, thin light digits, or segments.
            let face = crate::views::owner_look::clock_face();
            let pad = GLASS_PAD * k;
            let inner_w = glass_inner(b.ctx(), s, bw, tw);
            let glass_r = Rect::from_min_max(
                Pos2::new(r.left(), r.center().y - 17.0 * k),
                Pos2::new(r.left() + inner_w + 2.0 * pad, r.center().y + 17.0 * k),
            );
            let glass = crate::kit::lcd::glass(b, glass_r, s);
            let x0 = glass_r.right() - pad - (bw + tw + 2.0 * k);
            let fit = |c: Color32, need: f32| crate::kit::color::ensure_contrast(c, glass, need);
            let ink = match (recording, face) {
                (true, _) => fit(s.t.danger, 4.5),
                (false, ClockFace::Gold) => fit(s.t.readout_or(ink1(s), false), 4.5),
                (false, ClockFace::Fine) => fit(s.t.text, 7.0),
                (false, ClockFace::Segments) => {
                    fit(crate::kit::color::mix(s.t.highlight, s.t.text, 0.45), 4.5)
                }
            };
            let ti = if recording {
                ink
            } else if face == ClockFace::Segments {
                crate::kit::color::mix(ink, glass, 0.30)
            } else {
                fit(ink3(s), 4.5)
            };
            // r51:theme — the digits centred by their ink between the superscript's foot and
            // the glass's, a little smaller where a face is too tall for the clear glass kept
            // under them (they stood on the glass's edge: placed by the line's box).
            let over = r.center().y + (LEGEND_FOOT - 22.0) * k;
            let under = b.snap(glass_r.bottom());
            let ppp = b.ppp();
            if face == ClockFace::Segments {
                // Segments: bar.beat 22 tall set right in its room, the ticks 12 after it;
                // the unlit segments a ghost of the ink on the glass.
                let (scale, base) = stand(over, under, 22.0 * k, CLEAR * k, ppp);
                let ghost =
                    crate::kit::color::mix(glass, s.t.text, if s.t.dark { 0.07 } else { 0.09 });
                let (h, hs) = (22.0 * k * scale, 12.0 * k);
                let w = crate::kit::lcd::width(big, h);
                let start = (x0 + bw - w).max(x0);
                crate::kit::lcd::paint(b, start, base, h, big, ink, ghost, s);
                crate::kit::lcd::paint(b, x0 + bw + 2.0 * k, base, hs, small, ti, ghost, s);
            } else {
                // Bar.beat set right in its widest room, so the ticks never move; a position
                // longer than the room (bar 1 000 on) steps down a size rather than be cut.
                let fits = text::measure(b.ctx(), &Text::new(big, Role::Display, ink), s.tk()).x
                    <= bw + 0.5;
                let role = if fits { Role::Display } else { Role::Hero };
                let (top, foot, _) = text::figures_ink(b.ctx(), role, s.tk());
                let (scale, base) = stand(over, under, foot - top, CLEAR * k, ppp);
                let set = (role, s.tk() * scale);
                figures(b, (x0, x0 + bw), base, big, set, ink, true);
                // The ticks on the same foot.
                let to = x0 + bw + tw + 2.0 * k;
                let set = (Role::Hero, p::at_px(s, Role::Hero, TICKS_PX));
                figures(b, (x0 + bw, to), base, small, set, ti, false);
            }
            // The legend: a superscript in the glass's top right, over the ticks.
            let legend_r = on_baseline(
                glass_r,
                glass_r.left() + pad,
                glass_r.right() - pad * 0.75,
                LEGEND_FOOT,
                LEGEND_PX,
                s,
            );
            let li = if pattern {
                fit(s.t.highlight, 4.5)
            } else {
                fit(ink3(s), 4.5)
            };
            p::words_key(
                b,
                legend_r,
                "topbar.clock_caption",
                Role::Micro,
                LEGEND_PX,
                li,
                Align2::RIGHT_BOTTOM,
                s,
            );
            if compact {
                return;
            }
            // The time beside the glass, its own legend under it.
            let sx = glass_r.right() + 6.0 * k;
            let side = Rect::from_min_max(Pos2::new(sx, r.top()), Pos2::new(r.right(), r.bottom()));
            let time_r = on_baseline(side, sx, side.right(), 26.0, TIME_PX, s);
            if taking {
                // Recording: the take's time and its pulsing lamp in the time's place (the
                // song's time is in the clock's hint).
                views::record_options::paint_elapsed(b, app, time_r, s);
            } else {
                // A time longer than its room (past 99 minutes) steps down a size or two
                // rather than be cut.
                let w = time_r.width();
                let px = [TIME_PX, 11.0, 9.0]
                    .into_iter()
                    .find(|px| p::measure(b.ctx(), clock, Role::Body, *px, s) <= w)
                    .unwrap_or(8.0);
                p::words(
                    b,
                    time_r,
                    clock,
                    Role::Body,
                    px,
                    s.t.readout_or(ink2(s), true),
                    Align2::LEFT_BOTTOM,
                    s,
                );
            }
            let cap_r = on_baseline(side, sx, side.right(), 38.0, LEGEND_PX, s);
            p::words_key(
                b,
                cap_r,
                "topbar.time_caption",
                Role::Micro,
                LEGEND_PX,
                ink3(s),
                Align2::LEFT_BOTTOM,
                s,
            );
        });
    });
}

/// The clock's seconds at `pos` (the playhead): from the song's start, or in pattern mode
/// from the pattern's (`region_start`), through the tempo map where the music plays.
pub fn clock_seconds(
    project: &cantus_core::Project,
    pos: Ticks,
    region_start: Option<Ticks>,
) -> f64 {
    // The pattern plays where it lies in the song, at the tempo there (review 2: counted
    // from the song's start, a pattern at a faster bar ran at the first tempo).
    let from = region_start.unwrap_or(Ticks::ZERO);
    crate::views::bars::seconds_between(project, from, pos.max(from))
}
