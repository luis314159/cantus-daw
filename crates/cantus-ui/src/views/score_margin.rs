//! The conductor's margin (round 51, ADR 0202): each part's colour beside its name — the
//! track's —, the part being set in a cell of its own, a click on a name to set another; and
//! over the staves, once a system's top has gone out of view, its bars' numbers.

use super::score_paint::Placement;
use crate::app::CantusApp;
use crate::i18n::{t, tf};
use crate::kit;
use crate::kit::brush::Fill;
use crate::kit::color::{ensure_contrast, track_mark, with_alpha};
use crate::kit::hint::{self, Caps};
use crate::kit::text::{self, Role, Text};
use crate::kit::{Style, Tok};
use crate::score::Cached;
use cantus_core::TrackId;
use cantus_score::layout::{Page, SystemMap};
use egui::{pos2, vec2, Align2, Color32, Id, Painter, Rect, Sense, Ui};

/// The strip of bar numbers' height, points at 100 %.
pub const RULER_H: f32 = 18.0;

/// A part's name in one system.
pub(super) struct Cell {
    track: TrackId,
    name: String,
    colour: Color32,
    rect: Rect,
}

/// The names in view; none for a single part (its colour says nothing there).
pub(super) fn cells(
    app: &CantusApp,
    c: &Cached,
    page: &Page,
    pl: &Placement,
    rect: Rect,
    s: &Style,
) -> Vec<Cell> {
    if c.parts.len() < 2 {
        return Vec::new();
    }
    let mut out = Vec::new();
    for sys in &page.systems {
        if pl.at(0.0, sys.ink.1).y < rect.top() || pl.at(0.0, sys.ink.0).y > rect.bottom() {
            continue;
        }
        for (track, staves) in &c.parts {
            let Some(t) = app.project().track(*track) else {
                continue;
            };
            let (Some(a), Some(b)) = (
                sys.staff_tops.get(staves.start),
                staves
                    .end
                    .checked_sub(1)
                    .and_then(|e| Some(sys.staff_tops.get(e)? + sys.height(e))),
            ) else {
                continue;
            };
            let r = Rect::from_min_max(
                pos2(rect.left() + s.s(5.0), pl.at(0.0, *a).y - s.s(5.0)),
                pos2(pl.at(sys.names_x + 0.6, 0.0).x, pl.at(0.0, b).y + s.s(5.0)),
            );
            if r.intersects(rect) && r.width() > s.s(8.0) {
                out.push(Cell {
                    track: *track,
                    name: t.score.name.clone().unwrap_or_else(|| t.name.clone()),
                    colour: track_mark(crate::theme::track_color(t.color), &s.t),
                    rect: r,
                });
            }
        }
    }
    out
}

/// The pointer over the names: which it is on, and which was clicked.
pub(super) fn touch(
    ui: &Ui,
    cells: &[Cell],
    clip: Rect,
    body: Id,
) -> (Option<usize>, Option<TrackId>) {
    let (mut hot, mut to) = (None, None);
    for (i, cell) in cells.iter().enumerate() {
        let hit = cell.rect.intersect(clip);
        if !hit.is_positive() {
            continue;
        }
        let resp = ui.interact(hit, body.with(("part", i)), Sense::click());
        if resp.clicked() {
            to = Some(cell.track);
        }
        if resp.hovered() {
            hot = Some(i);
            let words = tf("score.margin.tip", &[("name", &cell.name)]);
            hint::set_text(ui.ctx(), &words, "", Caps::NONE);
            resp.on_hover_text(words);
        }
    }
    (hot, to)
}

/// Under the music: the colours, the cell of the part being set, and the one pointed at.
pub(super) fn paint(
    painter: &Painter,
    cells: &[Cell],
    chosen: Option<TrackId>,
    hot: Option<usize>,
    s: &Style,
) {
    kit::with_brush(painter, |b| {
        for (i, cell) in cells.iter().enumerate() {
            b.register(cell.rect, "score_part_cell", &[Tok::Well, Tok::Focus], &[]);
            let on = chosen == Some(cell.track);
            if on || hot == Some(i) {
                let a = if s.t.dark { 0.18 } else { 0.13 };
                let fill = with_alpha(s.t.selection, if on { a } else { a * 0.5 });
                b.rrect(b.snap_rect(cell.rect), s.s(4.0), Fill::Solid(fill));
            }
            let bar = Rect::from_min_max(
                pos2(cell.rect.left() + s.s(3.0), cell.rect.top() + s.s(5.0)),
                pos2(cell.rect.left() + s.s(6.0), cell.rect.bottom() - s.s(5.0)),
            );
            b.rrect(b.snap_rect(bar), s.s(1.5), Fill::Solid(cell.colour));
        }
    });
}

/// The system whose bars the strip numbers: the one across the top of the view, once its
/// first staff is out of sight.
pub(super) fn ruled<'a>(
    c: &Cached,
    page: &'a Page,
    pl: &Placement,
    rect: Rect,
    s: &Style,
) -> Option<&'a SystemMap> {
    if c.parts.len() < 2 {
        return None;
    }
    let under = rect.top() + s.s(RULER_H);
    let sys = page
        .systems
        .iter()
        .find(|y| pl.at(0.0, y.bottom).y > under)?;
    (pl.at(0.0, sys.top).y < rect.top()).then_some(sys)
}

/// Where a bar begins in a system: at its line, the first at the staff's edge.
pub(super) fn bar_xs(c: &Cached, sys: &SystemMap) -> Vec<(u32, f32)> {
    (sys.first_bar..=sys.last_bar)
        .filter_map(|b| {
            let bar = c.score.bars.get(b)?;
            let x = if b == sys.first_bar {
                sys.x0
            } else {
                sys.x_of(bar.start)?
            };
            Some((bar.number, x))
        })
        .collect()
}

/// The strip: *Bar*, and each bar's number over its beginning.
pub(super) fn ruler(
    painter: &Painter,
    c: &Cached,
    sys: &SystemMap,
    pl: &Placement,
    rect: Rect,
    s: &Style,
) {
    let r = Rect::from_min_size(rect.min, vec2(rect.width(), s.s(RULER_H)));
    kit::with_brush(painter, |b| {
        b.register(r, "score_ruler", &[Tok::Well, Tok::TextDim], &[]);
        b.rect(b.snap_rect(r), Fill::Solid(s.t.well));
        let y = b.snap_mid(r.bottom());
        b.hline(
            r.left(),
            r.right(),
            y,
            b.px(),
            with_alpha(s.t.text_dim, 0.55),
        );
        let ink = ensure_contrast(s.t.text_dim, s.t.well, 4.5);
        let words = |b: &mut kit::brush::Brush, x: f32, words: &str, right: bool| {
            let tx = Text::new(words, Role::Control, ink).caps(false);
            let w = text::measure(painter.ctx(), &tx, s.tk()).x + 1.0;
            let at = if right { x - w } else { x };
            if at < r.left() + s.s(4.0) {
                return 0.0;
            }
            let cell = Rect::from_min_size(pos2(at, r.top()), vec2(w, r.height()));
            let _ = text::paint(b, cell, &tx.align(Align2::LEFT_CENTER), s.tk());
            w
        };
        words(b, pl.at(sys.x0, 0.0).x - s.s(19.0), &t("score.bar"), true);
        let mut free = f32::NEG_INFINITY;
        for (number, x) in bar_xs(c, sys) {
            let x = pl.at(x, 0.0).x;
            b.vline(
                b.snap_mid(x),
                r.bottom() - s.s(6.0),
                r.bottom(),
                b.px(),
                with_alpha(s.t.text_dim, 0.8),
            );
            // Narrow bars: as many numbers as stand apart.
            if x + s.s(5.0) >= free {
                free = x + s.s(5.0) + words(b, x + s.s(5.0), &number.to_string(), false) + s.s(8.0);
            }
        }
    });
}
