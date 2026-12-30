//! Dragging on the score (round 51, ADR 0202, public issue #4): from the white, a box that
//! takes the notes it touches on every staff; from a note, the selection up or down with it —
//! heard at each step, one undo step, Esc to put it back.
//!
//! What a drag shows is drawn here too: the halos of the chosen notes, the heads where they
//! were, and how far they have gone.

use super::score_paint::{glyph_shape, Placement};
use crate::app::CantusApp;
use crate::i18n::{t, tf};
use crate::kit;
use crate::kit::brush::Fill;
use crate::kit::color::{ensure_contrast, with_alpha};
use crate::kit::text::{self, Role, Text};
use crate::kit::{Style, Tok};
use crate::score::Cached;
use crate::score_select::{Moving, NoteAt};
use crate::views::score_view::Place;
use cantus_score::display::Item;
use cantus_score::glyphs::EM_IN_SPACES;
use cantus_score::layout::Page;
use egui::{pos2, vec2, Align2, Painter, Pos2, Rect, Shape};
use std::collections::{HashMap, HashSet};

/// A drag going on.
pub struct Drag {
    pub(super) place: Place,
    what: What,
}

enum What {
    /// A box, its corners in the page's own units: it stays on the music while that scrolls.
    Box {
        from: (f32, f32),
        to: (f32, f32),
        add: bool,
        took: Vec<NoteAt>,
    },
    Move {
        press: Pos2,
        grabbed: NoteAt,
        moving: Moving,
        was: Was,
    },
}

/// The heads as they were when the drag began, by their note, in the page's order.
type Was = HashMap<NoteAt, Vec<Head>>;

struct Head {
    /// The staff in its part, and how far under that staff's top line.
    staff: usize,
    y: f32,
    glyph: char,
    scale: f32,
}

impl Drag {
    /// Begin where the button went down: on a note, moving it (and those chosen with it);
    /// elsewhere, a box. `add` (Shift) keeps what was chosen.
    pub(super) fn begin(
        app: &mut CantusApp,
        c: &Cached,
        page: &Page,
        (pl, press): (&Placement, Pos2),
        place: Place,
        add: bool,
    ) -> Option<Drag> {
        app.score.take_keys(place);
        let at = pl.back(press);
        let note = page.list.note_at(at.0, at.1, 0.8);
        let Some(grabbed) = note.and_then(|id| c.names.place(id)).map(NoteAt::from) else {
            let what = What::Box {
                from: at,
                to: at,
                add,
                took: Vec::new(),
            };
            return Some(Drag { place, what });
        };
        if !app.score_drawn(&c.names).contains(&note?) {
            app.score_click(grabbed, add);
        }
        let moving = app.score_lift(grabbed)?;
        let what = What::Move {
            press,
            grabbed,
            moving,
            was: heads(c, page, &app.score_drawn(&c.names)),
        };
        Some(Drag { place, what })
    }

    /// The pointer is at `p`: the box reaches it, or the notes go where it points.
    pub(super) fn to(
        &mut self,
        app: &mut CantusApp,
        c: &Cached,
        page: &Page,
        pl: &Placement,
        p: Pos2,
    ) {
        match &mut self.what {
            What::Box { from, to, took, .. } => {
                *to = pl.back(p);
                let ids = page.list.notes_in(*from, *to);
                *took = ids
                    .into_iter()
                    .filter_map(|id| c.names.place(id))
                    .map(NoteAt::from)
                    .collect();
            }
            What::Move { press, moving, .. } => {
                // A line and the space above it are half a space apart.
                let steps = ((press.y - p.y) / (pl.space * 0.5)).round() as i32;
                app.score_carry(moving, steps);
            }
        }
    }

    /// Whether the notes it goes past the edge for would come into view.
    pub(super) fn scrolls(&self) -> bool {
        matches!(self.what, What::Box { .. })
    }

    pub(super) fn end(self, app: &mut CantusApp) {
        match self.what {
            What::Box { took, add, .. } => app.score_take(&took, add),
            What::Move { moving, .. } => app.score_drop(moving),
        }
    }

    /// Esc: as if it had not begun.
    pub fn put_back(self, app: &mut CantusApp) {
        if let What::Move { moving, .. } = self.what {
            app.score_put_back(moving);
        }
    }

    /// The notes a box has taken so far, and whether they join those chosen.
    pub(crate) fn taking(&self) -> Option<(&[NoteAt], bool)> {
        match &self.what {
            What::Box { took, add, .. } => Some((took.as_slice(), *add)),
            What::Move { .. } => None,
        }
    }

    /// Under the music: the box.
    pub(super) fn paint_under(&self, painter: &Painter, pl: &Placement, s: &Style) {
        let What::Box { from, to, .. } = &self.what else {
            return;
        };
        let r = Rect::from_two_pos(pl.at(from.0, from.1), pl.at(to.0, to.1));
        kit::with_brush(painter, |b| {
            b.register(r, "score_box", &[Tok::Selection], &[]);
            let r = b.snap_rect(r);
            b.rrect(r, s.s(2.0), Fill::Solid(with_alpha(s.t.selection, 0.10)));
            b.rrect_stroke(r, s.s(2.0), s.s(1.2), with_alpha(s.t.selection, 0.86));
        });
    }

    /// Under the music: the heads where they were.
    pub(super) fn paint_was(
        &self,
        painter: &Painter,
        c: &Cached,
        page: &Page,
        pl: &Placement,
        s: &Style,
    ) {
        let What::Move { was, moving, .. } = &self.what else {
            return;
        };
        if moving.semitones == 0 {
            return;
        }
        let ink = with_alpha(s.t.text, 0.42);
        let em = EM_IN_SPACES * pl.space;
        let mut nth: HashMap<NoteAt, usize> = HashMap::new();
        for it in &page.list.items {
            let Some(at) = it.head().and_then(|id| c.names.place(id)).map(NoteAt::from) else {
                continue;
            };
            let Some(old) = was.get(&at) else { continue };
            let k = nth.entry(at).or_default();
            let head = old.get(*k);
            *k += 1;
            let (Some(h), Item::Glyph { x, y, .. }) = (head, it) else {
                continue;
            };
            let Some((_, top)) = c.staff(page, at.track, *y, Some(h.staff)) else {
                continue;
            };
            let from = top + h.y;
            if (from - y).abs() < 0.1 {
                continue; // A sharp or a flat of the same line: it would hide the new one.
            }
            if let Some(g) = glyph_shape(painter, h.glyph, em * h.scale, pl.at(*x, from), ink) {
                painter.add(g);
            }
        }
    }

    /// Over the music: how far the notes have gone, in the white under the staff.
    pub(super) fn paint_over(
        &self,
        ui: &egui::Ui,
        (c, page): (&Cached, &Page),
        pl: &Placement,
        (rect, p): (Rect, Pos2),
        s: &Style,
    ) {
        let What::Move {
            grabbed, moving, ..
        } = &self.what
        else {
            return;
        };
        if moving.semitones == 0 {
            return;
        }
        let words = said(moving.semitones);
        let x = Text::new(
            &words,
            Role::Control,
            ensure_contrast(s.t.text, s.t.menu, 4.5),
        )
        .caps(false)
        .align(Align2::CENTER_CENTER);
        let size = text::measure(ui.ctx(), &x, s.tk()) + vec2(s.s(20.0), 0.0);
        let size = vec2(size.x, s.s(24.0));
        let near = page
            .list
            .items
            .iter()
            .filter(|i| {
                i.head().and_then(|id| c.names.place(id)).map(NoteAt::from) == Some(*grabbed)
            })
            .map(|i| i.bounds())
            .min_by(|a, b| {
                let d = |r: &[f32; 4]| (pl.at(r[0], r[1]) - p).length_sq();
                d(a).total_cmp(&d(b))
            });
        let left = (p.x + s.s(7.0))
            .min(rect.right() - size.x - s.s(8.0))
            .max(rect.left() + s.s(8.0));
        let (x0, x1) = (
            pl.back(pos2(left, 0.0)).0 - 0.4,
            pl.back(pos2(left + size.x, 0.0)).0 + 0.4,
        );
        let y = near
            .and_then(|r| clear(c, page, grabbed, r[1], (x0, x1), size.y / pl.space))
            .map(|y| pl.at(0.0, y).y - size.y / 2.0)
            .filter(|y| *y > rect.top() && y + size.y < rect.bottom());
        let y = y.unwrap_or_else(|| (p.y + s.s(20.0)).min(rect.bottom() - size.y - s.s(8.0)));
        let r = Rect::from_min_size(pos2(left, y), size);
        // Asked for first: the context is locked while its data is written.
        let pass = ui.ctx().cumulative_pass_nr();
        ui.ctx().data_mut(|d| d.insert_temp(tag_id(), (pass, r)));
        kit::with_brush(ui.painter(), |b| {
            b.register(r, "score_tag", &[Tok::Menu, Tok::Text], &[]);
            let r = b.snap_rect(r);
            b.rrect(r, s.s(4.0), Fill::Solid(s.t.menu));
            b.rrect_stroke(
                r.shrink(b.px() * 0.5),
                s.s(4.0),
                b.px(),
                with_alpha(s.t.text, 0.28),
            );
            let _ = text::paint(b, r, &x, s.tk());
        });
    }
}

fn tag_id() -> egui::Id {
    egui::Id::new("score-moved-tag")
}

/// Where *+4 semitones* is drawn this frame (the tests look for it).
pub fn tag_at(ctx: &egui::Context) -> Option<Rect> {
    let (pass, r) = ctx.data(|d| d.get_temp::<(u64, Rect)>(tag_id()))?;
    (pass + 1 >= ctx.cumulative_pass_nr()).then_some(r)
}

/// *+4 semitones*, *−1 semitone*.
pub fn said(semitones: i32) -> String {
    let n = format!(
        "{}{}",
        if semitones < 0 { "−" } else { "+" },
        semitones.abs()
    );
    let one = semitones.abs() == 1;
    tf(
        if one {
            "score.moved_one"
        } else {
            "score.moved"
        },
        &[("n", &n)],
    )
}

/// The middle of the tallest clear run under the staff the head at `y` is on, down to the
/// next staff, between `xs`; `None` when nothing there is `tall`.
fn clear(c: &Cached, page: &Page, at: &NoteAt, y: f32, xs: (f32, f32), tall: f32) -> Option<f32> {
    let (sys, top) = c.staff(page, at.track, y, None)?;
    let from = top + 4.0;
    let next = sys
        .staff_tops
        .iter()
        .copied()
        .filter(|t| *t > from)
        .fold(f32::INFINITY, f32::min);
    let to = next.min(sys.ink.1.max(from) + tall + 1.0);
    let mut inked: Vec<(f32, f32)> = page.list.items[sys.items.0..sys.items.1]
        .iter()
        .map(|i| i.bounds())
        .filter(|b| b[2] >= xs.0 && b[0] <= xs.1 && b[3] > from && b[1] < to)
        // A bar line runs from staff to staff: the tag may stand on one.
        .filter(|b| !(b[1] <= from + 0.1 && b[3] >= to - 0.1))
        .map(|b| (b[1], b[3]))
        .collect();
    inked.push((to, to));
    inked.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut best = (0.0, from);
    let mut low = from;
    for (a, b) in inked {
        if a - low > best.0 {
            best = (a - low, (a + low) / 2.0);
        }
        low = low.max(b);
    }
    (best.0 >= tall).then_some(best.1)
}

fn heads(c: &Cached, page: &Page, chosen: &HashSet<u64>) -> Was {
    let mut out = Was::new();
    for it in &page.list.items {
        let Some(id) = it.head().filter(|id| chosen.contains(id)) else {
            continue;
        };
        let (
            Some(at),
            Item::Glyph {
                glyph, y, scale, ..
            },
        ) = (c.names.place(id), it)
        else {
            continue;
        };
        let at = NoteAt::from(at);
        let Some((staff, top)) = c.staff_of(page, at.track, *y) else {
            continue;
        };
        out.entry(at).or_default().push(Head {
            staff,
            y: y - top,
            glyph: glyph.codepoint(),
            scale: *scale,
        });
    }
    out
}

/// A pale ring of light round each chosen head: seen at once in a page of an orchestra.
pub(super) fn halos(
    painter: &Painter,
    page: &Page,
    pl: &Placement,
    s: &Style,
    clip: Rect,
    chosen: &HashSet<u64>,
) {
    if chosen.is_empty() {
        return;
    }
    let ink = with_alpha(s.t.selection, if s.t.dark { 0.28 } else { 0.21 });
    let seen = page.visible(pl.back(clip.min).1 - 2.0, pl.back(clip.max).1 + 2.0);
    for it in seen.iter().flat_map(|r| &page.list.items[r.clone()]) {
        if !it.head().is_some_and(|id| chosen.contains(&id)) {
            continue;
        }
        let b = it.bounds();
        let r = Rect::from_min_max(pl.at(b[0], b[1]), pl.at(b[2], b[3]));
        if r.intersects(clip) {
            let half = r.size() / 2.0 + vec2(s.s(3.0), s.s(2.5));
            painter.add(Shape::ellipse_filled(r.center(), half, ink));
        }
    }
}

/// What a drag on the staff does, for the help line.
pub(super) fn hint(ui: &egui::Ui) {
    kit::hint::fallback(ui.ctx(), &t("score.body.tip"), "", kit::hint::Caps::NONE);
}
