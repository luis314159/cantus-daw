//! r39:el-arrange — the ruler, the sections lane and the canvas's grid in Slate
//! (`des-arrange/README.md`, *Ruler and top lanes*, *Canvas*): bar numbers from 26 px a bar
//! (then every 2, 4, 8, 16), beats ticked from 6 px a beat and named from 40, the loop as a
//! band in the ruler's top 5 px, the time selection, the playhead's cap (hollow where play
//! started); under it the sections as named spans with their length, and the markers; the
//! grid in 4-bar groups by value, bars, beats and sixteenths by zoom, a section's start a
//! step stronger, the selected track's lane tinted, after the song's end a veil.

use super::slate::{say, Ink, W};
use super::{ticks_to_beats, TimelineGeometry, LOOP_LANE_H};
use crate::app::CantusApp;
use crate::kit::{Brush, Fill, Style, Tok};
use crate::views::ruler_mark::RulerMark;
use cantus_core::Ticks;
use egui::{pos2, vec2, Align2, Color32, Rect};

/// The ruler's height (logical px, punch lane apart), and the sections lane's.
/// r51:desk — board «Regla que guía»: the bars' row 28 (was 24), the sections 18 over it
/// (were 20 under it).
pub const RULER_H: f32 = 28.0;
pub const SECTIONS_H: f32 = 18.0;

/// What the ruler keeps between frames: where play started, and a text buffer.
#[derive(Debug, Default)]
pub struct State {
    /// The playhead while stopped: where the next play starts (the hollow cap).
    pub play_from: Ticks,
    buf: String,
    /// r51:desk — the playhead tab's words last measured, and their width: measured again
    /// only when the place they say changes (a measure lays the words out afresh).
    figures: Option<Figures>,
    /// r51:desk — where the tab was drawn last, and what it said (its words are glyphs, not a
    /// text a test can read whole).
    tab_at: Option<Rect>,
    words: String,
}

impl State {
    /// r51:desk — the playhead's tab as last drawn: its box and its place, bar.beat.sixteenth.
    pub fn tab(&self) -> Option<(Rect, &str)> {
        self.tab_at.map(|r| (r, self.words.as_str()))
    }
}

/// r51:desk — the playhead tab's figures, «0»–«9» and «.», each laid out once for its size,
/// scale and ink and painted as glyphs set in tabular widths: the tab's place changes every
/// sixteenth and costs no allocation when it does.
#[derive(Debug)]
struct Figures {
    key: (u32, u32, Color32, u64),
    glyphs: [std::sync::Arc<egui::Galley>; 11],
    /// A digit's cell (the widest digit), the dot's, the line's height.
    digit: f32,
    dot: f32,
    height: f32,
}

impl Figures {
    /// r51:window — its fonts too ([`crate::kit::cache::fonts_seen`]): a dark↔light switch
    /// rebuilds egui's font atlas, and glyphs laid out before it point at where the old
    /// glyphs were (`theme_roundtrip`: 83 pixels of the tab off after a round trip).
    fn key(b: &Brush, s: &Style, ink: Color32) -> (u32, u32, Color32, u64) {
        (
            s.tk().to_bits(),
            b.ppp().to_bits(),
            ink,
            crate::kit::cache::fonts_seen(b.ctx()),
        )
    }

    fn make(b: &mut Brush, s: &Style, ink: Color32) -> Option<Figures> {
        const CHARS: [&str; 11] = ["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "."];
        let mut out: Vec<std::sync::Arc<egui::Galley>> = Vec::with_capacity(11);
        for c in CHARS {
            out.push(super::slate::galley(b, c, W::Regular, 11.0, ink, s)?);
        }
        let digit = out[..10].iter().map(|g| g.size().x).fold(0.0, f32::max);
        let dot = out[10].size().x;
        let height = out.iter().map(|g| g.size().y).fold(0.0, f32::max);
        Some(Figures {
            key: Figures::key(b, s, ink),
            glyphs: out.try_into().ok()?,
            digit,
            dot,
            height,
        })
    }

    /// How wide `words` (figures and dots) is set.
    fn width(&self, words: &str) -> f32 {
        words
            .bytes()
            .map(|c| if c == b'.' { self.dot } else { self.digit })
            .sum()
    }

    /// Paint `words` from `x` with its line's top at `y`.
    fn paint(&self, b: &mut Brush, words: &str, x: f32, y: f32, ink: Color32) {
        let mut at = x;
        for c in words.bytes() {
            let (i, cell) = match c {
                b'0'..=b'9' => ((c - b'0') as usize, self.digit),
                b'.' => (10, self.dot),
                _ => continue,
            };
            let g = &self.glyphs[i];
            let gx = b.snap(at + (cell - g.size().x) * 0.5);
            b.text(egui::pos2(gx, b.snap(y)), g.clone(), ink, 0.0);
            at += cell;
        }
    }
}

const TOKENS: &[Tok] = &[
    Tok::Toolbar,
    Tok::Text,
    Tok::TextDim,
    Tok::Placeholder,
    Tok::Highlight,
    Tok::Readout,
    Tok::ReadoutSoft,
    Tok::LoopEdge,
];

/// Every how many bars a number is written at `bar_px` per bar.
pub fn label_every(bar_px: f32, k: f32) -> i64 {
    let mut every = 1i64;
    while bar_px * (every as f32) < 26.0 * k && every < 1024 {
        every *= 2;
    }
    every
}

/// The ruler: numbers, ticks, the loop band, the selection, the playhead's cap. `numbers`
/// is the band under the loop (and punch) lanes.
pub(super) fn paint(
    b: &mut Brush,
    app: &CantusApp,
    st: &mut State,
    geo: &TimelineGeometry,
    rect: Rect,
    numbers: Rect,
    s: &Style,
) {
    b.register(rect, "ruler", TOKENS, &[]);
    let ink = Ink::of(s);
    let k = s.k;
    let rect = b.snap_rect(rect);
    b.rect(rect, Fill::Solid(ink.surface));
    let p = app.project();
    let map = crate::views::bars::map(p);
    let first = geo.scroll_beats.max(0.0);
    let last = geo.beats(rect.right());
    let ts = p.time_signature;
    let per_bar = ts.numerator as f32 * 4.0 / ts.denominator as f32;
    let bar_px = per_bar * geo.px_per_beat;
    let every = label_every(bar_px, k);
    let playing = app.engine.is_playing();
    let pos = app.engine.position();
    if !playing {
        st.play_from = pos;
    }
    let play_bar = map.bbt(pos).0;
    // r51:desk — the bars' row, under the sections: the loop lane at its top, the numbers.
    let bars_top = geo.markers.map_or(rect.top(), |m| m.1);
    // The loop, while it is on, as a band over the whole row (board «Regla que guía»: the
    // accent at 16 %, its top 2 pt and its two ends solid; were a 5-px band at the top).
    let lp = p.loop_region.as_ref();
    if let (Some(l), true) = (lp, p.loop_enabled) {
        let x0 = geo.x(ticks_to_beats(l.start)).max(rect.left());
        let x1 = geo.x(ticks_to_beats(l.end)).min(rect.right());
        if x1 > x0 {
            let r = Rect::from_min_max(pos2(x0, bars_top + k), pos2(x1, numbers.bottom() - k));
            b.rect(b.snap_rect(r), Fill::Solid(Ink::a(ink.accent, 0.16)));
        }
    }
    // Beat and sixteenth ticks, and bars' ticks.
    let beat_px = geo.px_per_beat;
    let bottom = numbers.bottom();
    let beats_named = beat_px >= 40.0 * k;
    crate::views::bars::ladder(&map, first, last, beat_px, 6.0 * k, |l| {
        let x = geo.x(l.beat);
        if l.bar {
            return;
        }
        // r51:desk — the beats 6 pt in ink 3 (board «Regla que guía»; were 4 in ink 4).
        b.vline(x, bottom - 6.0 * k, bottom, b.px(), ink.ink3);
    });
    if beats_named {
        let step = 0.25;
        let mut beat = (first / step).floor() * step;
        while beat <= last {
            if (beat.fract() * 4.0).round() as i64 % 4 != 0 {
                let x = geo.x(beat);
                b.vline(x, bottom - 2.0 * k, bottom, b.px(), ink.ink4);
            }
            beat += step;
        }
    }
    // r51:theme — the playhead's tab first, so the numbers it covers are left out.
    let tab_at = st.measure_tab(b, app, geo, &map, rect, s);
    // Bars: a labelled one a line from y+8 and its number; the rest a 7-px tick.
    let mut digits = crate::views::clips_chrome::Digits::default();
    let chips = super::tempo::chips(app);
    crate::views::bars::each_bar(&map, first, last, |n, start, len| {
        let x = geo.x(start);
        let labelled = (n - 1).rem_euclid(every) == 0;
        // r51:desk — a numbered bar's tick 15 pt in ink 2 beside its number, the others 7.
        if labelled {
            b.vline(x, bottom - 15.0 * k, bottom, b.px(), ink.ink2);
        } else {
            b.vline(x, bottom - 7.0 * k, bottom, b.px(), ink.ink3);
        }
        // A metre change's chip after the number, from 36 px a bar.
        let mut after = 0.0;
        let tick = crate::views::beats_to_ticks(start);
        if len * beat_px >= 36.0 * k {
            if let Some((_, sig)) = chips.iter().find(|(t, _)| *t == tick) {
                let r =
                    super::tempo::chip_rect(b.ctx(), x + 3.0 * k, numbers.top(), bottom, *sig, s);
                after = super::tempo::paint_chip(b, r, *sig, false, s) + 2.0 * k;
            }
        }
        if labelled {
            // r51:desk — the numbers in the words' ink, Regular 11 at the row's top, the
            // playing bar's Medium (board «Regla que guía»; were the readout's gold).
            let (c, wt) = if n == play_bar {
                (ink.ink1, W::Medium)
            } else {
                (ink.ink1, W::Regular)
            };
            let r = Rect::from_min_max(
                pos2(x + 4.0 * k + after, bottom - 24.0 * k),
                pos2(x + len * beat_px * every as f32 - 2.0 * k, bottom - 8.0 * k),
            );
            // Round 43 (a review: "11" cut in half at the ruler's end): a number is written
            // whole or not at all.
            let label = digits.fmt(n);
            let w = super::slate::width(b.ctx(), label, wt, 11.0, s);
            if r.left() + w <= rect.right() && !covered(tab_at, r.left(), w, k) {
                let _ = say(b, r, label, wt, 11.0, c, Align2::LEFT_CENTER, s);
            }
        }
        // Beats named "41.2" when close.
        if beats_named {
            let beats = len.round() as i64;
            for j in 1..beats {
                let bx = geo.x(start + j as f32);
                if bx > rect.right() || bx < rect.left() - 40.0 * k {
                    continue;
                }
                st.buf.clear();
                use std::fmt::Write as _;
                let _ = write!(st.buf, "{n}.{}", j + 1);
                let r = Rect::from_min_max(
                    pos2(bx + 4.0 * k, bottom - 24.0 * k),
                    pos2(bx + 40.0 * k, bottom - 8.0 * k),
                );
                // Its room first: it is measured only beside the tab.
                if covered(tab_at, r.left(), r.width(), k) {
                    let w = super::slate::width(b.ctx(), &st.buf, W::Regular, 11.0, s);
                    if covered(tab_at, r.left(), w, k) {
                        continue;
                    }
                }
                let _ = say(
                    b,
                    r,
                    &st.buf,
                    W::Regular,
                    11.0,
                    ink.ink3,
                    Align2::LEFT_CENTER,
                    s,
                );
            }
        }
    });
    // The transport's marks (the loop band's ends, the playhead's cap) in the playhead's
    // colour in a recessed family: the accent in Slate (the same token there), the logo's
    // gold in Slate Lapis (r39:lapis).
    let mark = if super::look::calm() {
        s.t.text // r48:arrange — the playhead in the words' ink, the snap line in the accent
    } else if s.t.system.recessed() {
        s.t.playhead
    } else {
        ink.accent
    };
    // The loop band: the bars' row's top; on, 2 pt of the accent over the row's band and its
    // two ends the row's height (r51:desk, board «Regla que guía»); off, a quiet 5-px band.
    if let Some(l) = lp {
        let x0 = geo.x(ticks_to_beats(l.start));
        let x1 = geo.x(ticks_to_beats(l.end));
        let on = p.loop_enabled;
        let band = if on {
            Rect::from_min_max(pos2(x0, bars_top + k), pos2(x1, bars_top + 3.0 * k))
        } else {
            Rect::from_min_max(pos2(x0, bars_top), pos2(x1, bars_top + 5.0 * k))
        };
        let (fill, end) = if on {
            (ink.accent, ink.accent)
        } else {
            (Ink::a(ink.ink4, 0.45), ink.ink3)
        };
        if on {
            b.rect(b.snap_rect(band), Fill::Solid(fill));
        } else {
            b.rrect(band, 1.5 * k, Fill::Solid(fill));
        }
        // r39:lapis2 — the region's edges along its whole length, where the theme gives
        // them a colour (the logo's gold in Slate Lapis; Slate draws none).
        let edge = s.t.loop_edge;
        if edge.a() > 0 && !on {
            let e = Ink::a(crate::kit::color::opaque(edge), 0.4);
            let px = b.px();
            b.hline(x0, x1, band.top() + 0.5 * px, px, e);
            b.hline(x0, x1, band.bottom() - 0.5 * px, px, e);
        }
        for (x, start) in [(x0, true), (x1, false)] {
            let e = if on {
                let (a, z) = if start {
                    (x, x + 2.0 * k)
                } else {
                    (x - 2.0 * k, x)
                };
                Rect::from_min_max(pos2(a, bars_top + k), pos2(z, numbers.bottom() - k))
            } else {
                Rect::from_center_size(pos2(x, bars_top + 3.5 * k), vec2(2.0 * k, 7.0 * k))
            };
            b.rect(b.snap_rect(e), Fill::Solid(end));
        }
    }
    // The time selection.
    if let Some((from, to)) = app.time_selection {
        let x0 = geo.x(ticks_to_beats(from));
        let x1 = geo.x(ticks_to_beats(to));
        let r = Rect::from_min_max(pos2(x0, bars_top + 4.0 * k), pos2(x1, bottom));
        b.rect(b.snap_rect(r), Fill::Solid(Ink::a(ink.ink1, 0.08)));
        for x in [x0, x1] {
            b.vline(x, r.top(), r.bottom(), b.px(), ink.ink3);
        }
    }
    // The playhead's cap at the ruler's foot; where play started, hollow.
    // Where play started, hollow — but not where the tab's line already stands (play just
    // began there): the two never touch (r51:desk).
    let from = geo.x(ticks_to_beats(st.play_from));
    if playing && cap_shown(geo.x(ticks_to_beats(pos)), from, k) {
        cap(b, from, bottom, &ink, (true, mark), k);
    }
    // r51:desk — the playhead's tab at the bars' row's top (board «Regla que guía»): its
    // place, bar.beat.sixteenth, on the accent, pointing down at its line.
    let _ = mark;
    st.tab_at = tab_at.map(|m| {
        b.snap_rect(Rect::from_min_max(
            pos2(m.left, bars_top),
            pos2(m.right, bars_top + TAB_H * k),
        ))
    });
    if let (Some(m), Some(r), Some(f)) = (tab_at, st.tab_at, &st.figures) {
        tab(b, m.x, r, bottom, &st.words, f, s);
    }
}

impl State {
    /// r51:theme — the playhead's words, and where their tab lies across the ruler `rect`;
    /// none while the playhead is out of view.
    fn measure_tab(
        &mut self,
        b: &mut Brush,
        app: &CantusApp,
        geo: &TimelineGeometry,
        map: &cantus_core::TempoMap,
        rect: Rect,
        s: &Style,
    ) -> Option<RulerMark> {
        let pos = app.engine.position();
        let (bar, beat, tick) = map.bbt(pos);
        self.words.clear();
        {
            use std::fmt::Write as _;
            let sixteenth = tick / (cantus_core::PPQ / 4) + 1;
            let _ = write!(self.words, "{bar}.{beat}.{sixteenth}");
        }
        // Its figures laid out once and set as glyphs: a frame of a playing song costs the
        // tab no allocation, whatever place it says.
        let ink = s.t.primary_ink;
        if self
            .figures
            .as_ref()
            .is_none_or(|f| f.key != Figures::key(b, s, ink))
        {
            self.figures = Figures::make(b, s, ink);
        }
        let w = self.figures.as_ref()?.width(&self.words) + 14.0 * s.k;
        let x = geo.x(ticks_to_beats(pos));
        RulerMark::at(x, w, rect)
    }
}

/// r51:theme — whether the tab covers words `w` wide from `left` in the bars' row, or comes
/// within two points of them: they are left out whole.
fn covered(tab: Option<RulerMark>, left: f32, w: f32, k: f32) -> bool {
    tab.is_some_and(|m| m.covers(left, w, 2.0 * k))
}

/// r51:desk — the song's end in the ruler (board «Regla que guía»): its 2-pt line in ink 3
/// down the ruler and «End» beside it, in the sections' lane (the bars' row without it).
pub(super) fn end_mark(
    b: &mut Brush,
    app: &CantusApp,
    geo: &TimelineGeometry,
    rect: Rect,
    s: &Style,
) {
    let p = app.project();
    if p.content_end().0 <= 0 {
        return;
    }
    let x = geo.x(ticks_to_beats(p.content_end()));
    if x < rect.left() || x > rect.right() {
        return;
    }
    let k = s.k;
    let ink = Ink::of(s);
    let line = Rect::from_min_max(
        pos2(x, rect.top() + 2.0 * k),
        pos2(x + 2.0 * k, rect.bottom()),
    );
    b.rect(b.snap_rect(line), Fill::Solid(ink.ink3));
    let (top, bottom) = geo
        .markers
        .unwrap_or((rect.top(), rect.top() + SECTIONS_H * k));
    let word = Rect::from_min_max(pos2(x + 8.0 * k, top), pos2(x + 80.0 * k, bottom));
    let _ = say(
        b,
        word,
        crate::views::clips_chrome::word("arrange_look.end"),
        W::Medium,
        12.0,
        ink.ink2,
        Align2::LEFT_CENTER,
        s,
    );
}

/// r51:desk — the playhead's tab: `words` on the accent in the box `r`, its
/// point 4 pt under it at `x`, its line down to `bottom` 1.5 pt wide.
fn tab(b: &mut Brush, x: f32, r: Rect, bottom: f32, words: &str, figures: &Figures, s: &Style) {
    let k = s.k;
    let ink = s.t.primary_ink;
    let accent = super::calm::grid::inks(s).playhead;
    let ww = figures.width(words);
    b.rrect(r, s.r(3.0), Fill::Solid(accent));
    figures.paint(
        b,
        words,
        r.center().x - ww * 0.5,
        r.center().y - figures.height * 0.5,
        ink,
    );
    let pts = [
        pos2((x - 5.0 * k).max(r.left()), r.bottom()),
        pos2((x + 5.0 * k).min(r.right()), r.bottom()),
        pos2(x, r.bottom() + TAB_POINT * k),
    ];
    b.polygon(&pts, accent);
    b.rect(
        Rect::from_min_max(pos2(x - 0.75 * k, r.bottom()), pos2(x + 0.75 * k, bottom)),
        Fill::Solid(accent),
    );
}

/// r51:desk — the tab's height and its point's: 16 + 4 = 20 pt of the bars' row's 28, so the
/// hollow cap (its foot's 7.5) stays below it wherever the two are.
const TAB_H: f32 = 16.0;
const TAB_POINT: f32 = 4.0;
/// The hollow cap's half width.
const CAP_HALF: f32 = 4.5;

/// r51:desk — whether the hollow cap where play started is drawn beside the playhead at
/// `x`: not within a point of the tab's line and point (they would touch).
fn cap_shown(x: f32, from: f32, k: f32) -> bool {
    (from - x).abs() > (CAP_HALF + 5.0 + 1.0) * k
}

/// The playhead's cap: a 9 × 7.5 pentagon pointing down at `y`.
fn cap(b: &mut Brush, x: f32, y: f32, ink: &Ink, (hollow, mark): (bool, Color32), k: f32) {
    let pts = [
        pos2(x - 4.5 * k, y - 7.5 * k),
        pos2(x + 4.5 * k, y - 7.5 * k),
        pos2(x + 4.5 * k, y - 3.0 * k),
        pos2(x, y),
        pos2(x - 4.5 * k, y - 3.0 * k),
    ];
    if hollow {
        b.polygon(&pts, ink.ink2);
        let inner = pts.map(|p| {
            pos2(
                x + (p.x - x) * 0.72,
                y - 7.5 * k + (p.y - (y - 7.5 * k)) * 0.72 + 0.8 * k,
            )
        });
        b.polygon(&inner, ink.surface);
    } else {
        b.polygon(&pts, mark);
    }
}

/// The loop lane's height (the press band at the ruler's top).
pub fn loop_lane() -> f32 {
    LOOP_LANE_H
}

#[path = "arrangement_grid.rs"]
mod grid;
pub(super) use grid::{grid, overlay};
#[path = "arrangement_sections.rs"]
pub mod sections;

#[cfg(test)]
mod tab_tests {
    use super::*;

    /// r51:desk — the hollow «play from» cap never touches the playhead's tab, wherever the
    /// two are: the tab (16) and its point (4) end above the cap's top (7.5 over the row's
    /// foot) in the 28-pt bars' row, and where they would meet across, the cap stands aside.
    #[test]
    fn the_play_from_cap_never_touches_the_tab() {
        for k in [1.0f32, 1.25, 2.0] {
            // The bars' row: the loop lane at its top, the numbers to its foot.
            let (top, bottom) = (100.0 * k, 100.0 * k + RULER_H * k);
            let tab_foot = top + (TAB_H + TAB_POINT) * k;
            let cap_top = bottom - 7.5 * k;
            assert!(
                cap_top > tab_foot,
                "{k}: the cap below the tab and its point"
            );
            let x = 400.0 * k;
            let half_w = 30.0 * k; // a tab «12.4.3» is about 60 pt wide at 11 pt
            for i in -400..=400 {
                let from = x + i as f32 * 0.25 * k;
                if !cap_shown(x, from, k) {
                    continue;
                }
                let cap = Rect::from_min_max(
                    pos2(from - CAP_HALF * k, cap_top),
                    pos2(from + CAP_HALF * k, bottom),
                );
                let boxed =
                    Rect::from_min_max(pos2(x - half_w, top), pos2(x + half_w, top + TAB_H * k));
                let point = Rect::from_min_max(
                    pos2(x - 5.0 * k, top + TAB_H * k),
                    pos2(x + 5.0 * k, tab_foot),
                );
                let line =
                    Rect::from_min_max(pos2(x - 0.75 * k, tab_foot), pos2(x + 0.75 * k, bottom));
                for part in [boxed, point, line] {
                    assert!(!cap.intersects(part), "{k}: cap at {from} against {part:?}");
                }
            }
        }
    }
}
