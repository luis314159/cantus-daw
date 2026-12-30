//! The score on screen (round 32, ADR 0075; round 51, ADR 0202): a staff under the piano
//! roll (one long system that follows the playhead and scrolls sideways with the wheel) and
//! the Score pane (a track's part, or several stacked as a conductor's score, in systems
//! wrapped to the pane, scrolling down) — the engraving cached per edit and size, notes
//! chosen by a click or a box, dragged up and down, and the keys editing
//! (`crate::score::keys`).

use super::score_drag::{self, Drag};
use super::score_margin as margin;
use super::score_paint::{paint_page, Placement, ScoreInk};
use crate::app::CantusApp;
use crate::kit::Style;
use crate::score::{self, Cached, Scope};
use crate::score_scope::Source;
use crate::score_select::NoteAt;
use cantus_core::{ClipId, TrackId};
use cantus_score::layout::{Format, Page};
use egui::{pos2, vec2, PointerButton, Pos2, Rect, Response, Sense, Ui, Vec2};

/// Where a score is drawn.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Place {
    Split,
    Pane,
}

/// The margin round the engraving, points at 100 %.
const PAD: f32 = 10.0;
/// How long the picture of what was shown before stays for one still being drawn, seconds:
/// a small score is there sooner, and nothing blinks.
const PATIENCE: f64 = 0.15;

/// The staff under the piano roll: carve it off the bottom of `full` when it is open (a
/// handle on its top edge resizes it) and return what is left for the piano roll.
pub fn carve(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    track: TrackId,
    clip: ClipId,
    full: Rect,
) -> Rect {
    if !app.score.split_open {
        // r45:roll-views — the tab lane sits between the roll and the staff (ADR 0172).
        return super::tab_view::carve(app, ui, track, clip, full);
    }
    let s = Style::current();
    let max_h = (full.height() - s.s(160.0)).max(s.s(60.0));
    let h = s.s(app.score.split_h).clamp(s.s(60.0), max_h);
    let rect = Rect::from_min_max(pos2(full.left(), full.bottom() - h), full.max);
    let handle = Rect::from_min_max(
        pos2(full.left(), rect.top() - s.s(3.0)),
        pos2(full.right(), rect.top() + s.s(3.0)),
    );
    let hr = ui.interact(handle, ui.id().with("score-split-handle"), Sense::drag());
    if hr.dragged() {
        app.score.split_h = ((h - hr.drag_delta().y) / s.k).clamp(60.0, 2000.0);
    }
    if hr.hovered() || hr.dragged() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeVertical);
    }
    let bar_h = s.s(super::clips_chrome::TOOLBAR_H);
    let bar = Rect::from_min_max(rect.min, pos2(rect.right(), rect.top() + bar_h));
    let body_r = Rect::from_min_max(pos2(rect.left(), bar.bottom()), rect.max);
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(bar));
    let scope = Scope::Clip(track, clip);
    super::score_bar::toolbar(app, &mut child, Some(scope), Place::Split);
    body(app, ui, body_r, scope, Place::Split);
    let rest = Rect::from_min_max(full.min, pos2(full.right(), rect.top() - s.s(4.0)));
    super::tab_view::carve(app, ui, track, clip, rest) // r45:roll-views
}

/// The Score pane: what `ScoreUi::source` says.
pub fn show(app: &mut CantusApp, ui: &mut egui::Ui) {
    let scope = crate::score_scope::pane_scope(app);
    super::score_bar::toolbar(app, ui, scope, Place::Pane);
    let rect = ui.available_rect_before_wrap();
    ui.allocate_rect(rect, Sense::hover());
    match scope {
        Some(scope) => body(app, ui, rect, scope, Place::Pane),
        None => {
            release(app, ui, rect);
            blank(app, Place::Pane);
            match app.score.source {
                Source::Selection => {
                    let how = Some("score.empty.tracks.how");
                    super::score_empty::say(ui, rect, "score.empty.tracks", how)
                }
                _ => super::score_empty::say(ui, rect, "score.none", None),
            }
        }
    }
}

/// Nothing to draw: not the last picture either, it is of other tracks.
fn blank(app: &mut CantusApp, place: Place) {
    if let Some(d) = app.score.drag.take() {
        d.put_back(app);
    }
    put_back(app, place, None);
    if place == Place::Pane {
        app.score.pane_current = true;
        app.score.pane_waits = None;
    }
}

fn body(app: &mut CantusApp, ui: &mut Ui, rect: Rect, scope: Scope, place: Place) {
    let s = Style::current();
    app.score.drawn_pass = ui.ctx().cumulative_pass_nr();
    let space = s.k
        * match place {
            Place::Split => app.score.split_space,
            Place::Pane => app.score.pane_space,
        };
    let pad = s.s(PAD);
    let format = match place {
        Place::Split => Format::Continuous,
        Place::Pane => Format::Wrap {
            width: ((rect.width() - 2.0 * pad) / space).max(30.0),
        },
    };
    release(app, ui, rect);
    if let Some(why) = crate::score_scope::nothing(app, scope) {
        blank(app, place);
        let how = (why == "score.empty.kits").then_some("score.source.kits.why");
        return super::score_empty::say(ui, rect, why, how);
    }
    ui.painter()
        .with_clip_rect(rect)
        .rect_filled(rect, 0.0, s.t.well);
    let mut cache = match place {
        Place::Split => app.score.split_cache.take(),
        Place::Pane => app.score.pane_cache.take(),
    };
    let id = ui.id().with(("score-body", place == Place::Split));
    let resp = ui.interact(rect, id, Sense::click_and_drag());
    // r51:conductor — several tracks are engraved on a thread of their own; until theirs
    // lands the last engraving stays, or, when it is of another score, the parts' names and
    // empty staves take its place.
    let bars = |app: &CantusApp, c: &Option<Cached>| {
        let c = c.as_ref().filter(|c| c.shows(app, scope));
        c.map(|c| c.score.bars.len())
    };
    let was = bars(app, &cache);
    let current = crate::score_job::bring(app, ui.ctx(), &mut cache, scope, format);
    if bars(app, &cache) != was {
        // The bar over it counted the bars before this picture was there.
        ui.ctx().request_repaint();
    }
    if place == Place::Pane {
        app.score.pane_current = current;
    }
    let ours = current || cache.as_ref().is_some_and(|c| c.shows(app, scope));
    if place == Place::Pane {
        let now = ui.input(|i| i.time);
        let since = (!ours).then(|| app.score.pane_waits.unwrap_or(now));
        app.score.pane_waits = since;
        if let Some(t) = since {
            if now - t >= PATIENCE {
                super::score_empty::skeleton(app, ui, rect, scope, format, (space, pad));
                return put_back(app, place, cache);
            }
            let left = PATIENCE - (now - t);
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_secs_f64(left));
        } else {
            app.score.skeleton = None;
        }
    }
    let page = cache
        .as_ref()
        .and_then(|c| Some((c, c.engraved.pages.first()?)));
    if let Some((c, page)) = page {
        let v = View {
            rect,
            space,
            pad,
            place,
            ours,
        };
        draw(app, ui, &s, &resp, (c, page), v);
    }
    put_back(app, place, cache);
}

/// Where and how large the page is shown.
#[derive(Copy, Clone)]
struct View {
    rect: Rect,
    space: f32,
    pad: f32,
    place: Place,
    /// The picture is of what the project says to show, though maybe an edit behind.
    ours: bool,
}

impl View {
    fn placement(&self, at: Vec2) -> Placement {
        Placement {
            origin: self.rect.min + vec2(self.pad, self.pad) - at,
            space: self.space,
        }
    }
}

fn draw(
    app: &mut CantusApp,
    ui: &mut Ui,
    s: &Style,
    resp: &Response,
    (c, page): (&Cached, &Page),
    v: View,
) {
    let (rect, place) = (v.rect, v.place);
    let pointer = ui.input(|i| i.pointer.latest_pos());
    let at = scroll(app, ui, s, resp, (c, page), v, pointer);
    let pl = v.placement(at);
    // The names in the margin are over the staves' own ground: a press there is theirs.
    let cells = match place {
        Place::Pane if v.ours => margin::cells(app, c, page, &pl, rect, s),
        _ => Vec::new(),
    };
    let ruled = (place == Place::Pane)
        .then(|| margin::ruled(c, page, &pl, rect, s))
        .flatten();
    let strip = if ruled.is_some() {
        s.s(margin::RULER_H)
    } else {
        0.0
    };
    let below = Rect::from_min_max(pos2(rect.left(), rect.top() + strip), rect.max);
    let (hot, part) = margin::touch(ui, &cells, below, resp.id);
    if resp.hovered() && hot.is_none() {
        score_drag::hint(ui);
    }
    gesture(app, ui, resp, (c, page), (&pl, v), pointer);
    let chosen = app.score_drawn(&c.names);
    let painter = ui.painter().with_clip_rect(below);
    let lit = super::score_bar::chosen(app, &c.key.tracks);
    margin::paint(&painter, &cells, lit, hot, s);
    score_drag::halos(&painter, page, &pl, s, below, &chosen);
    if let Some(d) = app.score.drag.as_ref().filter(|d| d.place == place) {
        d.paint_under(&painter, &pl, s);
        d.paint_was(&painter, c, page, &pl, s);
    }
    let ink = ScoreInk {
        ink: s.t.text,
        selected: s.t.selection,
    };
    paint_page(&painter, page, &pl, &ink, &|id| chosen.contains(&id), below);
    playhead(app, &painter, s, (c, page), &pl);
    entry(app, &painter, s, (c, page), &pl);
    if let Some(sys) = ruled {
        margin::ruler(&ui.painter().with_clip_rect(rect), c, sys, &pl, rect, s);
    }
    if let (Some(d), Some(p)) = (
        app.score.drag.as_ref().filter(|d| d.place == place),
        pointer,
    ) {
        d.paint_over(ui, (c, page), &pl, (rect, p), s);
    }
    if let Some(t) = part {
        app.score_part(t);
    }
}

/// The wheel, the scroll bar, a box dragged past the edge, and the playhead being followed;
/// Ctrl and the wheel for the size. Returns how far the page is scrolled.
fn scroll(
    app: &mut CantusApp,
    ui: &mut Ui,
    s: &Style,
    resp: &Response,
    (c, page): (&Cached, &Page),
    v: View,
    pointer: Option<Pos2>,
) -> Vec2 {
    let (rect, place, space, pad) = (v.rect, v.place, v.space, v.pad);
    let content = vec2(page.list.width, page.list.height) * space + Vec2::splat(2.0 * pad);
    let (mut sx, mut sy) = match place {
        Place::Split => (app.score.split_scroll, 0.0),
        Place::Pane => (0.0, app.score.pane_scroll),
    };
    if resp.hovered() || (resp.contains_pointer() && resp.dragged()) {
        let (d, zoom) = ui.input(|i| (i.smooth_scroll_delta, i.modifiers.command));
        if zoom {
            let z = match place {
                Place::Split => &mut app.score.split_space,
                Place::Pane => &mut app.score.pane_space,
            };
            if d.y != 0.0 {
                *z = (*z * (1.0 + d.y * 0.002)).clamp(score::SPACE_RANGE.0, score::SPACE_RANGE.1);
            }
        } else {
            match place {
                Place::Split => sx -= if d.x != 0.0 { d.x } else { d.y },
                Place::Pane => sy -= d.y,
            }
        }
    }
    let dragging = app.score.drag.as_ref().filter(|d| d.place == place);
    if let (Some(p), true) = (pointer, dragging.is_some_and(Drag::scrolls)) {
        // As far past the edge as the pointer is, so fast it goes.
        let dt = ui.input(|i| i.stable_dt).min(0.1);
        let past = |p: f32, lo: f32, hi: f32| (p - hi).max(0.0) - (lo - p).max(0.0);
        let by = match place {
            Place::Split => vec2(past(p.x, rect.left(), rect.right()), 0.0),
            Place::Pane => vec2(0.0, past(p.y, rect.top(), rect.bottom())),
        };
        if by != Vec2::ZERO {
            (sx, sy) = (sx + by.x * 12.0 * dt, sy + by.y * 12.0 * dt);
            ui.ctx().request_repaint();
        }
    }
    let still = app.score.drag.is_none();
    if !app.score.follow {
        app.score.followed = None;
    }
    if let (true, Some((_, si, x))) = (
        app.score.follow && app.engine.is_playing() && still,
        c.engraved.locate(app.engine.position().0),
    ) {
        match place {
            Place::Split => {
                let px = x * space + pad;
                if px - sx > rect.width() * 0.8 || px < sx {
                    sx = px - rect.width() * 0.25;
                }
            }
            Place::Pane => {
                let sys = &page.systems[si];
                let top = (sys.top - 6.0) * space + pad;
                let bottom = (sys.bottom + 6.0) * space + pad;
                // A system taller than the pane is entered at its top, and then left where
                // the reader scrolled it.
                let tall = bottom - top > rect.height();
                let away = bottom - sy > rect.height() || top < sy;
                if away && (!tall || app.score.followed != Some(si)) {
                    sy = top;
                }
                app.score.followed = Some(si);
            }
        }
    }
    let most = (content - rect.size()).max(Vec2::ZERO);
    if place == Place::Pane && most.y > 0.5 {
        let bar = Rect::from_min_max(pos2(rect.right() - s.s(9.0), rect.top()), rect.max);
        let mut start = sy.clamp(0.0, most.y) / content.y;
        let len = rect.height() / content.y;
        crate::kit::widgets::scrollbar(ui, bar, resp.id.with("scroll"), &mut start, len);
        sy = start * content.y;
    }
    let at = vec2(sx, sy).clamp(Vec2::ZERO, most);
    match place {
        Place::Split => app.score.split_scroll = at.x,
        Place::Pane => app.score.pane_scroll = at.y,
    }
    at
}

/// A click chooses, a drag boxes or moves.
fn gesture(
    app: &mut CantusApp,
    ui: &Ui,
    resp: &Response,
    (c, page): (&Cached, &Page),
    (pl, v): (&Placement, View),
    pointer: Option<Pos2>,
) {
    let place = v.place;
    let (shift, press) = ui.input(|i| (i.modifiers.shift, i.pointer.press_origin()));
    if resp.drag_started_by(PointerButton::Primary) && v.ours && app.score.entry.is_none() {
        if let Some(old) = app.score.drag.take() {
            old.end(app);
        }
        if let Some(p) = press {
            app.score.drag = Drag::begin(app, c, page, (pl, p), place, shift);
        }
    }
    if let Some(mut d) = app.score.drag.take_if(|d| d.place == place) {
        if let Some(p) = pointer.filter(|_| v.ours) {
            d.to(app, c, page, pl, p);
        }
        if resp.dragged_by(PointerButton::Primary) {
            app.score.drag = Some(d);
        } else {
            d.end(app);
        }
    }
    if !resp.clicked() {
        return;
    }
    let Some(p) = resp.interact_pointer_pos() else {
        return;
    };
    let (x, y) = pl.back(p);
    let note = page
        .list
        .note_at(x, y, 0.8)
        .and_then(|id| c.names.place(id));
    let mut on = page
        .systems
        .iter()
        .filter(|sy| y >= sy.top - 4.0 && y <= sy.bottom + 4.0);
    let tick = on.next().and_then(|sy| sy.tick_at(x));
    app.score.take_keys(place);
    click_at(app, note.map(Into::into), tick, shift);
}

/// The playhead, through every staff of the system it is in, its mark above them.
fn playhead(
    app: &CantusApp,
    painter: &egui::Painter,
    s: &Style,
    (c, page): (&Cached, &Page),
    pl: &Placement,
) {
    let Some((_, si, x)) = c.engraved.locate(app.engine.position().0) else {
        return;
    };
    let sys = &page.systems[si];
    let (a, b) = (pl.at(x, sys.top - 2.4), pl.at(x, sys.bottom + 1.5));
    painter.line_segment([a, b], egui::Stroke::new(1.5 * s.k, s.t.playhead));
    let mark = [(-4.5, -5.0), (4.5, -5.0), (0.0, 1.0)].map(|(dx, dy)| a + vec2(dx, dy) * s.k);
    painter.add(egui::Shape::convex_polygon(
        mark.to_vec(),
        s.t.playhead,
        egui::Stroke::NONE,
    ));
}

/// The entry cursor.
fn entry(
    app: &CantusApp,
    painter: &egui::Painter,
    s: &Style,
    (c, page): (&Cached, &Page),
    pl: &Placement,
) {
    let at = app.score.entry.and_then(|e| c.engraved.locate(e.at));
    let Some((_, si, x)) = at else { return };
    let sys = &page.systems[si];
    let r = Rect::from_min_max(
        pl.at(x - 0.6, sys.top - 1.5),
        pl.at(x + 1.8, sys.bottom + 1.5),
    );
    let ink = crate::kit::color::with_alpha(s.t.selection, 0.22);
    painter.rect_filled(r, 2.0 * s.k, ink);
}

/// A press elsewhere takes the keys away from the score; one in another area of the workspace,
/// the edits too (a menu is no area: Edit ▸ Delete is chosen there for the score's notes).
fn release(app: &mut CantusApp, ui: &egui::Ui, rect: Rect) {
    use super::workspace::Pane;
    use super::workspace_fold::PaneAt;
    if !ui.input(|i| i.pointer.primary_pressed())
        || ui.rect_contains_pointer(rect)
        || app.score.bar_hovered
    {
        return;
    }
    app.score.focused = false;
    let at = ui.ctx().pointer_latest_pos();
    let area = at.map(|p| app.workspace.pane_at(ui.ctx(), p));
    if matches!(area, Some(PaneAt::Area(p)) if p != Pane::Score) {
        app.score.let_go();
    }
}

fn put_back(app: &mut CantusApp, place: Place, cache: Option<Cached>) {
    match place {
        Place::Split => app.score.split_cache = cache,
        Place::Pane => app.score.pane_cache = cache,
    }
}

/// A click on the staff: a notehead selects its note (Shift adds or takes it away) and its
/// clip becomes the selected one; while entering notes, the cursor moves to the click's beat.
fn click_at(app: &mut CantusApp, note: Option<NoteAt>, tick: Option<i64>, shift: bool) {
    match note {
        Some(at) => app.score_click(at, shift),
        None => {
            if !shift {
                app.set_score_notes(Vec::new(), None);
            }
            let map = app.project().tempo_map();
            if let (Some(e), Some(t)) = (app.score.entry.as_mut(), tick) {
                // To the beat (or the value's grid) under the click.
                let bar = map.bar_start(cantus_core::Ticks(t)).0;
                let step = e.dur.ticks().min(cantus_core::time::PPQ);
                e.at = bar + ((t - bar) / step) * step;
            }
        }
    }
}
