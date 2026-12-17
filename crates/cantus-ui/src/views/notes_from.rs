//! The faces of a track that takes another's notes (round 50, ADR 0191; the approved board is
//! `docs/round50/design/notes-A`): the inspector's rows — **Notes from**, **Takes** and
//! **Transpose** —, the mark on the track's header that names its source, and the list both
//! open. What they do is `crate::notes_from`.

use super::arrangement::slate::{self, W};
use super::inspector::look::Lead;
use super::inspector::sheet::{self, Range, Sheet};
use crate::app::CantusApp;
use crate::kit::color::ensure_contrast;
use crate::kit::glyph::{self, Glyph};
use crate::kit::hint::{self, Caps};
use crate::kit::menu::{Check, Item};
use crate::kit::text::Src;
use crate::kit::{Brush, Function, State, Style};
use crate::notes_from::{candidates, tap_key};
use cantus_core::notes_from::{NoteTap, NotesFrom, MAX_NOTES_TRANSPOSE};
use cantus_core::{Command, MergeKey, TrackId};
use egui::{pos2, vec2, Align2, Color32, Context, Id, Order, Rect, Sense};

/// What the inspector's rows ask for.
#[derive(Copy, Clone, Debug)]
pub enum Act {
    /// The list of the tracks, under the field at the rect; `None` closes it.
    Sources(TrackId, Option<Rect>),
    /// The list of where along the source.
    Taps(TrackId, Option<Rect>),
}

pub fn apply(app: &mut CantusApp, a: Act) {
    match a {
        Act::Sources(t, at) => {
            app.notes_from.menu = at.map(|r| (t, r));
            app.notes_from.on_mark = false;
        }
        Act::Taps(t, at) => app.notes_from.tap_menu = at.map(|r| (t, r)),
    }
}

/// *Notes from* and, while the track takes another's, *Takes* and *Transpose*.
pub fn rows(sh: &mut Sheet<'_>, app: &CantusApp, id: TrackId) {
    let project = app.project();
    let Some(track) = project.track(id) else {
        return;
    };
    let from = track
        .notes_from
        .filter(|f| project.track(f.track).is_some());
    let source = from.and_then(|f| project.track(f.track));
    let name = match source {
        Some(t) => sheet::name(&t.name),
        None => sheet::name(sh.fmt.tr("notes_from.own")),
    };
    let lead = if source.is_some() {
        Lead::Mark(Glyph::Note)
    } else {
        Lead::None
    };
    let open = app.notes_from.menu.filter(|m| m.0 == id).map(|m| m.1);
    if let Some(at) = field(
        sh,
        ("insp-notes-from", id),
        "notes_from.row",
        "notes_from.row.tip",
        lead,
        &name,
        open,
    ) {
        sh.acts
            .push(super::inspector::Act::NotesFrom(Act::Sources(id, at)));
    }
    let (Some(from), Some(source)) = (from, source) else {
        return;
    };
    // A source with no hosted plug-in gives what it plays (`Project::notes_source`).
    let tap = match from.tap {
        NoteTap::Generated if source.instrument.external().is_none() => NoteTap::Played,
        tap => tap,
    };
    let word = sheet::name(sh.fmt.tr(tap_key(tap)));
    let open = app.notes_from.tap_menu.filter(|m| m.0 == id).map(|m| m.1);
    if let Some(at) = field(
        sh,
        ("insp-notes-tap", id),
        "notes_from.tap",
        "notes_from.tap.tip",
        Lead::None,
        &word,
        open,
    ) {
        sh.acts
            .push(super::inspector::Act::NotesFrom(Act::Taps(id, at)));
    }
    let most = f32::from(MAX_NOTES_TRANSPOSE);
    sh.param_row(
        "notes_from.transpose",
        Id::new(("insp-notes-transpose", id)),
        f32::from(from.transpose),
        &Range::lin(-most, most, 0.0).bipolar().stepped(true),
        false,
        semitones,
        Function::Source,
        false,
        |v| {
            super::inspector::Act::Merge(
                Command::SetTrackNotesFrom {
                    track: id,
                    from: Some(NotesFrom {
                        transpose: v.round().clamp(-most, most) as i8,
                        ..from
                    }),
                },
                MergeKey::of(&("notes-from-transpose", id.0)),
            )
        },
    );
}

/// "+12 st".
fn semitones(v: f32, b: &mut String) {
    use std::fmt::Write as _;
    let n = v.round() as i32;
    let _ = match n {
        0 => write!(b, "0 st"),
        n if n < 0 => write!(b, "\u{2212}{} st", -n),
        n => write!(b, "+{n} st"),
    };
}

/// A label and its field: what a click asks for — open under the field, or closed — and the
/// field's place when it moved under an open list. `None` when nothing changes.
fn field(
    sh: &mut Sheet<'_>,
    id: (&'static str, TrackId),
    label: &str,
    tip: &'static str,
    lead: Lead,
    value: &str,
    open: Option<Rect>,
) -> Option<Option<Rect>> {
    let row = sh.field_row();
    sh.label(row.label, label, false);
    let r = sh.ui.interact(row.value, Id::new(id), Sense::click());
    crate::kit::widgets::note_field(row.value, value);
    if r.hovered() {
        hint::set_text(
            sh.ui.ctx(),
            super::clips_chrome::word(tip),
            "",
            Caps {
                menu: true,
                ..Caps::NONE
            },
        );
    }
    let st = State::of(&r, open.is_some());
    super::inspector::look::field(sh.b, &sh.s, row.value, st, lead, value, "", true);
    if r.clicked() {
        return Some(open.is_none().then_some(row.value));
    }
    // Opened from here: the list follows the field as the inspector scrolls.
    open.filter(|at| at.width() == row.value.width() && *at != row.value)
        .map(|_| Some(row.value))
}

/// The open lists, over everything.
pub fn frame(app: &mut CantusApp, ctx: &Context) {
    sources(app, ctx);
    taps(app, ctx);
}

/// A press outside `sheet` and the field it hangs from, or Esc.
fn closes(ctx: &Context, sheet: Rect, anchor: Rect) -> bool {
    let at = ctx.pointer_interact_pos().unwrap_or_default();
    ctx.input(|i| i.key_pressed(egui::Key::Escape))
        || (ctx.input(|i| i.pointer.any_pressed()) && !sheet.contains(at) && !anchor.contains(at))
}

/// *This track*, then the others: a colour, a name, what it plays — or why not.
fn sources(app: &mut CantusApp, ctx: &Context) {
    let Some((track, anchor)) = app.notes_from.menu else {
        return;
    };
    let Some(tr) = app.project().track(track) else {
        app.notes_from.menu = None;
        return;
    };
    let now = tr.notes_from.map(|f| f.track);
    let rows = candidates(app.project(), track);
    let on = |yes: bool| if yes { Check::On } else { Check::None };
    let mut items = vec![
        Item::Action {
            label: Src::Key("notes_from.own"),
            check: on(now.is_none()),
            shortcut: None,
            submenu: false,
            enabled: true,
        },
        Item::Separator,
        Item::Band(Src::Key("notes_from.others")),
    ];
    let first = items.len();
    items.extend(rows.iter().map(|c| Item::Action {
        label: Src::Str(&c.name),
        check: on(now == Some(c.id)),
        shortcut: Some(&c.note),
        submenu: false,
        enabled: c.enabled,
    }));
    let bars: Vec<(usize, Color32)> = rows
        .iter()
        .enumerate()
        .map(|(i, c)| (first + i, crate::theme::track_color(c.color)))
        .collect();
    let id = Id::new("notes-from-sources");
    let d = crate::kit::menu::with_colour_bars(&bars, || {
        crate::kit::menu::dropdown(ctx, id, Order::Foreground, anchor, &items, 200.0, |_, _| {})
    });
    let chosen = d.clicks.clicked.filter(|i| items[*i].is_action());
    if let Some(i) = chosen {
        let source = i.checked_sub(first).and_then(|k| rows.get(k)).map(|c| c.id);
        app.notes_from.menu = None;
        app.take_notes_from(track, source);
    } else if closes(ctx, d.sheet, anchor) {
        app.notes_from.menu = None;
    }
}

/// Where along the source: what is written, what it plays, what its plug-in generates.
fn taps(app: &mut CantusApp, ctx: &Context) {
    let Some((track, anchor)) = app.notes_from.tap_menu else {
        return;
    };
    let p = app.project();
    let from = p.track(track).and_then(|t| t.notes_from);
    let Some((from, source)) = from.and_then(|f| Some((f, p.track(f.track)?))) else {
        app.notes_from.tap_menu = None;
        return;
    };
    let hosted = source.instrument.external().is_some();
    let list = [NoteTap::Written, NoteTap::Played, NoteTap::Generated];
    let offered = |t: NoteTap| t != NoteTap::Generated || hosted;
    let now = if offered(from.tap) {
        from.tap
    } else {
        NoteTap::Played
    };
    let taps: Vec<NoteTap> = list.into_iter().filter(|t| offered(*t)).collect();
    let items: Vec<Item<'_>> = taps
        .iter()
        .map(|t| Item::Action {
            label: Src::Key(tap_key(*t)),
            check: Check::Radio(*t == now),
            shortcut: None,
            submenu: false,
            enabled: true,
        })
        .collect();
    let id = Id::new("notes-from-taps");
    let d =
        crate::kit::menu::dropdown(ctx, id, Order::Foreground, anchor, &items, 160.0, |_, _| {});
    if let Some(tap) = d.clicks.clicked.and_then(|i| taps.get(i)).copied() {
        app.notes_from.tap_menu = None;
        if tap != from.tap {
            app.exec(Command::SetTrackNotesFrom {
                track,
                from: Some(NotesFrom { tap, ..from }),
            });
        }
    } else if closes(ctx, d.sheet, anchor) {
        app.notes_from.tap_menu = None;
    }
}

/// The glyph and the gap before the name of a header's mark, and the gap before the mark.
const GLYPH: f32 = 10.0;
const GAP: f32 = 2.0;
const BEFORE: f32 = 8.0;

/// A header's second line shared between its own words and the mark that names the track's
/// source: both whole when they fit, the mark at least three fifths of it when not. `None`
/// for a line too short for a mark.
pub fn share(room: Rect, words: f32, mark: f32, k: f32) -> (Rect, Option<Rect>) {
    let least = (GLYPH + GAP + 12.0) * k;
    if room.width() < least {
        return (room, None);
    }
    let before = if words > 0.0 { BEFORE * k } else { 0.0 };
    let free = room.width() - before;
    let shared = mark.min((free - words).max(free * 0.6));
    let own = (free - shared).min(words).max(0.0);
    // Less than a letter or two says nothing: the mark takes the line.
    let (own, before, mark) = if own < 14.0 * k {
        (0.0, 0.0, mark)
    } else {
        (own, before, shared)
    };
    let words = Rect::from_min_size(room.min, vec2(own, room.height()));
    let x = words.right() + before;
    let end = (x + mark).min(room.right());
    let mark = Rect::from_min_max(pos2(x, room.top()), pos2(end, room.bottom()));
    (words, Some(mark))
}

/// How wide the mark of a track that takes `source`'s notes is, whole.
pub fn mark_width(ctx: &Context, source: &str, s: &Style) -> f32 {
    (GLYPH + GAP) * s.k + slate::width(ctx, source, W::Regular, 11.0, s) + 1.0
}

/// Paint it in `rect` on `ground`: a note and the source's name, in the highlight.
pub fn mark(b: &mut Brush, rect: Rect, source: &str, ground: Color32, s: &Style) {
    let ink = ensure_contrast(s.t.highlight, ground, 4.5);
    let g = Rect::from_center_size(
        pos2(rect.left() + GLYPH * 0.5 * s.k, rect.center().y),
        vec2(GLYPH, GLYPH) * s.k,
    );
    glyph::paint(b, g, Glyph::Note, ink);
    let at = Rect::from_min_max(pos2(g.right() + GAP * s.k, rect.top()), rect.max);
    let _ = slate::say(b, at, source, W::Regular, 11.0, ink, Align2::LEFT_CENTER, s);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn room(w: f32) -> Rect {
        Rect::from_min_size(pos2(10.0, 4.0), vec2(w, 14.0))
    }

    #[test]
    fn a_line_with_room_shows_both_whole() {
        let (w, m) = share(room(200.0), 40.0, 60.0, 1.0);
        let m = m.expect("a mark");
        assert_eq!((w.left(), w.width()), (10.0, 40.0));
        assert_eq!((m.left(), m.width()), (58.0, 60.0));
    }

    #[test]
    fn a_short_line_keeps_the_mark_readable_inside_it() {
        for width in [30.0, 50.0, 80.0, 110.0] {
            let r = room(width);
            let (w, m) = share(r, 90.0, 90.0, 1.0);
            let m = m.expect("a mark");
            assert!(m.width() >= 24.0, "{width}: {m:?}");
            assert!(r.contains_rect(m) && r.contains_rect(w), "{width}");
            assert!(w.right() <= m.left(), "{width}: {w:?} under {m:?}");
        }
        assert_eq!(share(room(20.0), 10.0, 60.0, 1.0), (room(20.0), None));
    }

    #[test]
    fn the_transposition_reads_as_semitones() {
        let said = |v| {
            let mut b = String::new();
            semitones(v, &mut b);
            b
        };
        assert_eq!(said(12.0), "+12 st");
        assert_eq!(said(-5.0), "\u{2212}5 st");
        assert_eq!(said(0.0), "0 st");
    }
}
