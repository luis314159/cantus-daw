//! The arrangement's calm dress (round 48, ADR 0186), the owner's board
//! `docs/round48/design/desk/5v2-arrangement-*`: **the headers** here — a body tinted by
//! *Track colour* (the mixer's preference, `kit::desk_tokens`), a 3-pt edge in the track's
//! colour, its number, its name and the line that says what it plays; four fixed places at
//! the right for M, S, record and automation, a badge lit where it was clicked; a level bar
//! that draws nothing at rest. The clips are `arrangement_calm_clip.rs`, the grid and the
//! drag `arrangement_calm_grid.rs`. Round 47's dress stays whole behind
//! [`super::look::calm`].

use super::head::{Key, Look, Rects, TOKENS};
use super::look::{self, TrackButtons};
use super::slate::{say, W};
use crate::kit::color::{ensure_contrast, mix};
use crate::kit::desk_tokens::{self, Desk, Face, Touch};
use crate::kit::popup_fit::PopupFit as _; // r51:window — issue #6
use crate::kit::{Brush, Fill, Style};
use cantus_core::Track;
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect};

#[path = "arrangement_calm_clip.rs"]
pub mod clip;
#[path = "arrangement_calm_grid.rs"]
pub mod grid;
#[path = "arrangement_calm_notes.rs"]
pub mod notes;
#[path = "arrangement_calm_words.rs"]
pub mod words;

/// Where the four buttons' centres are, in points from the header's right edge, and how
/// wide the place each is clicked in is.
pub const SLOTS: [(f32, f32); 4] = [(73.0, 19.0), (54.0, 19.0), (35.0, 19.0), (16.0, 18.0)];
/// The buttons' places are this tall.
const SLOT_H: f32 = 22.0;
/// A lit button's badge.
const BADGE: f32 = 16.0;
/// The colour's edge.
const EDGE: f32 = 3.0;
/// The name and the line under it start here.
const TEXT_X: f32 = 24.0;

/// Lay out a calm header in `row` (as [`super::head::rects`], which calls it).
pub fn rects(row: Rect, depth: usize, n: usize, glyph: bool, s: &Style) -> Rects {
    let k = s.k;
    let indent = 12.0 * k * depth as f32;
    let (x0, mid, h) = (row.left() + indent, row.center().y, row.height());
    let single = h < 40.0 * k;
    // The lines, as one block in the row's middle: the name and what it plays, and on a
    // tall row the level and the inserts under them.
    let has_level = h >= 60.0 * k;
    let has_inserts = h >= 88.0 * k;
    let block = 14.0 * (1.0 + f32::from(u8::from(!single)))
        + 18.0 * (f32::from(u8::from(has_level)) + f32::from(u8::from(has_inserts)));
    let top = mid - block * 0.5 * k;
    // Inside its row, however short.
    let line = |y: f32, l: f32, r: f32| {
        Rect::from_min_max(
            pos2(l, (top + y * k - k).max(row.top())),
            pos2(r, (top + (y + 14.0) * k + k).min(row.bottom())),
        )
    };
    let mut keys = [Rect::NOTHING; 4];
    // A narrow header's two keys take the last two places; a folder's, its tracks' own.
    let first = if n == 2 && row.width() < 170.0 * k {
        2
    } else {
        0
    };
    for (i, r) in keys.iter_mut().enumerate().take(n.min(4)) {
        let (from_right, w) = SLOTS[(first + i).min(3)];
        *r = Rect::from_center_size(
            pos2(row.right() - from_right * k, mid),
            vec2(w * k, (SLOT_H * k).min(h)),
        );
    }
    let well = Rect::from_min_max(keys[0].min, keys[n.clamp(1, 4) - 1].max);
    let more = Rect::from_center_size(
        pos2(well.left() - 7.0 * k, mid),
        vec2(12.0 * k, (16.0 * k).min(h)),
    );
    let right = more.left() - 2.0 * k;
    let text_x = x0 + TEXT_X * k;
    let name_band = line(0.0, text_x, right);
    let glyph_r = Rect::from_center_size(
        pos2(text_x + 6.0 * k, name_band.center().y),
        vec2(12.0 * k, 12.0 * k),
    );
    let name_left = if glyph {
        glyph_r.right() + 4.0 * k
    } else {
        text_x
    };
    let name = Rect::from_min_max(pos2(name_left, name_band.top()), name_band.max);
    let number = Rect::from_min_max(
        pos2(x0 + 6.5 * k, name_band.top()),
        pos2(text_x - k, name_band.bottom()),
    );
    let line2 = (!single).then(|| line(14.0, text_x, right));
    let kind = Rect::from_center_size(
        pos2(
            x0 + 11.0 * k,
            line2.map_or(name_band.center().y, |l| l.center().y),
        ),
        vec2(9.0 * k, 9.0 * k),
    );
    let mw = look::now().meters.width().max(3.0) * k;
    let meter = Rect::from_min_max(
        pos2(row.right() - 2.0 * k - mw, row.top() + 6.0 * k),
        pos2(row.right() - 2.0 * k, row.bottom() - 7.0 * k),
    );
    let level = has_level.then(|| line(32.0, text_x, right));
    let inserts = has_inserts.then(|| line(50.0, text_x, right));
    Rects {
        row,
        number,
        glyph: glyph_r,
        name,
        line2,
        kind,
        keys,
        n,
        well,
        more,
        meter,
        level,
        inserts,
    }
}

/// A track's colour as the desk wears it: the mixer's band, the header's edge, the hue of
/// its clips (`Desk::hue`).
pub fn hue(colour: Color32, s: &Style) -> Color32 {
    desk_tokens::of(&s.t).hue(colour)
}

/// How a header is met.
pub fn touch(selected: bool, hovered: bool) -> Touch {
    if selected {
        Touch::Selected
    } else if hovered {
        Touch::Hover
    } else {
        Touch::Rest
    }
}

/// A header's ground: its face and its edge in the track's colour, the line under it, and —
/// chosen — a 1-pt outline in the highlight. Returns what its words wear.
pub fn ground(
    b: &mut Brush,
    row: Rect,
    hue: Option<Color32>,
    edge: Color32,
    touched: Touch,
    s: &Style,
) -> Face {
    let d = desk_tokens::of(&s.t);
    let face = d.face(hue, desk_tokens::track_colour(), touched);
    let row = b.snap_rect(row);
    let px = b.px();
    b.rect(row, Fill::Solid(s.t.toolbar));
    let tile = Rect::from_min_max(row.min, pos2(row.right(), row.bottom() - px));
    b.rect(tile, Fill::Solid(face.fill));
    let e = Rect::from_min_max(tile.min, pos2(tile.left() + EDGE * s.k, tile.bottom()));
    b.rect(b.snap_rect(e), Fill::Solid(edge));
    if touched == Touch::Selected {
        let w = (s.k * b.ppp()).round().max(1.0) / b.ppp();
        let o = Rect::from_min_max(pos2(b.snap(e.right()), tile.top()), tile.max);
        for r in [
            Rect::from_min_max(o.min, pos2(o.right(), o.top() + w)),
            Rect::from_min_max(pos2(o.left(), o.bottom() - w), o.max),
            Rect::from_min_max(
                pos2(o.right() - w, o.top() + w),
                pos2(o.right(), o.bottom() - w),
            ),
        ] {
            b.rect(r, Fill::Solid(s.t.highlight));
        }
    }
    face
}

/// What a button draws where it is.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Button {
    /// Nothing.
    Hidden,
    /// Its glyph.
    Glyph,
    /// Its glyph, in what it lights in.
    Lit,
    /// Its badge.
    Badge,
}

/// What a button shows, `on` or not, under the pointer's header (`hovered`) or not, by the
/// user's *Track buttons*.
pub fn button(on: bool, hovered: bool, by: TrackButtons) -> Button {
    match (on, hovered, by) {
        (true, false, TrackButtons::OnHover) => Button::Lit,
        (true, ..) => Button::Badge,
        (false, true, _) | (false, _, TrackButtons::Always) => Button::Glyph,
        (false, false, _) => Button::Hidden,
    }
}

/// Whether a track's key is lit: its automation's, where it has any.
pub fn lit(tr: &Track, key: Key, look: Look) -> bool {
    match key {
        Key::Mute => tr.muted,
        Key::Solo => tr.soloed,
        Key::Arm => tr.armed,
        Key::Auto => look.lanes,
    }
}

/// Paint one calm track header; returns where its name's letters are. Its words are
/// [`super::head::track`]'s.
#[allow(clippy::too_many_arguments)]
pub fn track(
    b: &mut Brush,
    r: &Rects,
    tr: &Track,
    number: &str,
    line2: &str,
    from: &str,
    level_text: &str,
    inserts: &str,
    frozen_word: &str,
    look: Look,
    s: &Style,
) -> super::head::Drawn {
    let k = s.k;
    let t = &s.t;
    b.register(r.row, "track_header", TOKENS, &[]);
    let hue = hue(crate::theme::track_color(tr.color), s);
    let edge = look.folder.map_or(hue, |f| self::hue(f, s));
    let touched = touch(look.selected, look.hovered);
    let face = ground(b, r.row, Some(hue), edge, touched, s);
    if look.folder.is_some() {
        // In a folder: the folder's edge, its own colour a bar at the indent.
        let x = r.row.left() + 12.0 * k * look.depth as f32 + 2.0 * k;
        let bar = Rect::from_min_max(
            pos2(x, r.row.top() + 5.0 * k),
            pos2(x + 2.0 * k, r.row.bottom() - 6.0 * k),
        );
        b.rect(b.snap_rect(bar), Fill::Solid(hue));
    }
    // A track another's solo silences steps back.
    let name_ink = if look.silenced { face.ink } else { face.text };
    // How far the words may run: to the first button drawn.
    let by = look::now().buttons;
    let shown = |key: Key| button(lit(tr, key, look), look.hovered, by);
    let first = super::head::KEYS
        .iter()
        .take(r.n)
        .enumerate()
        .find(|(_, key)| shown(**key) != Button::Hidden)
        .map_or(r.meter.left() - 4.0 * k, |(i, _)| {
            r.keys[i].center().x - 11.0 * k
        });
    let _ = say(
        b,
        r.number,
        number,
        W::Regular,
        10.0,
        face.ink,
        Align2::LEFT_CENTER,
        s,
    );
    let (mut letters, mut source) = (None, None);
    if !look.renaming {
        // r48:kits — short of «…» while the pointer is on the header and it shows.
        let end = if look.hovered {
            first.min(r.more.left() - 2.0 * k)
        } else {
            first
        };
        let room = Rect::from_min_max(r.name.min, pos2(end, r.name.bottom()));
        letters = say(
            b,
            room,
            &tr.name,
            W::Medium,
            12.0,
            name_ink,
            Align2::LEFT_CENTER,
            s,
        )
        .map(|p| Rect::from_x_y_ranges(p.rect.x_range(), r.name.y_range()));
    }
    if let Some(l2) = r.line2 {
        let rec = super::rec::layout(r, tr, s);
        let controls = [rec.monitor, rec.disclosure]
            .into_iter()
            .flatten()
            .filter(|_| super::rec::shown(tr, look.hovered))
            .map(|c| c.left() - 2.0 * k)
            .fold(f32::INFINITY, f32::min);
        let mut x = l2.left();
        if tr.frozen.is_some() {
            let w = super::slate::width(b.ctx(), frozen_word, W::SemiBold, 10.0, s);
            let tag = Rect::from_min_size(
                pos2(x, l2.center().y - 6.5 * k),
                vec2(w + 8.0 * k, 13.0 * k),
            );
            let fill = mix(face.fill, t.highlight, 0.18);
            b.rrect(tag, s.r(3.0), Fill::Solid(fill));
            let ink = ensure_contrast(t.highlight, fill, 4.5);
            let c = Align2::CENTER_CENTER;
            let _ = say(b, tag, frozen_word, W::SemiBold, 10.0, ink, c, s);
            x = tag.right() + 6.0 * k;
        }
        let mut room =
            Rect::from_min_max(pos2(x, l2.top()), pos2(first.min(controls), l2.bottom()));
        if !from.is_empty() {
            // r50:notes
            (room, source) = super::head::notes_mark(b, room, line2, from, face.fill, s);
        }
        if room.width() > 8.0 * k {
            let _ = say(
                b,
                room,
                line2,
                W::Regular,
                11.0,
                face.ink,
                Align2::LEFT_CENTER,
                s,
            );
        }
    }
    if let Some(lv) = r.level {
        super::head::level_line(b, lv, tr.gain_db, level_text, face, s);
    }
    if let Some(ins) = r.inserts {
        let room = Rect::from_min_max(ins.min, pos2(first, ins.bottom()));
        let _ = say(
            b,
            room,
            inserts,
            W::Regular,
            10.0,
            face.ink,
            Align2::LEFT_CENTER,
            s,
        );
    }
    for (i, key) in super::head::KEYS.iter().copied().enumerate().take(r.n) {
        paint_button(
            b,
            r.keys[i].center(),
            key,
            shown(key),
            look.hot == Some(key),
            face,
            s,
        );
    }
    if look.more {
        dots(b, r.more.center(), face.ink, k);
    }
    if !tr.muted && !look.silenced {
        meter(b, r.meter, look.level, face.fill, s);
    }
    if look.over {
        over(b, over_rect(r.meter, k), s);
    }
    super::head::edges(b, r.row, look, s);
    super::head::Drawn {
        letters,
        from: source,
    }
}

/// A folder's calm row: its face, the chevron in the number's place, its name, M and S.
#[allow(clippy::too_many_arguments)]
pub fn folder(
    b: &mut Brush,
    row: Rect,
    name: &str,
    hue: Color32,
    line2: &str,
    look: super::head::FolderLook,
    s: &Style,
) -> (Rects, Option<Rect>) {
    let k = s.k;
    let r = rects(row, 0, 2, false, s);
    b.register(row, "folder_header", TOKENS, &[]);
    let hue = self::hue(hue, s);
    let touched = touch(look.selected, look.hovered);
    let face = ground(b, row, Some(hue), hue, touched, s);
    super::head::chevron(
        b,
        pos2(r.number.left() + 5.0 * k, r.number.center().y),
        look.open,
        face.ink,
        k,
    );
    let by = look::now().buttons;
    let keys = [(Key::Mute, look.muted), (Key::Solo, look.soloed)];
    let shown = |on: bool| button(on, look.hovered, by);
    let first = keys
        .iter()
        .enumerate()
        .find(|(_, (_, on))| shown(*on) != Button::Hidden)
        .map_or(r.meter.left() - 4.0 * k, |(i, _)| {
            r.keys[i].center().x - 11.0 * k
        });
    let mut letters = None;
    if !look.renaming {
        let room = Rect::from_min_max(r.name.min, pos2(first, r.name.bottom()));
        let ink = if look.muted { face.ink } else { face.text };
        letters = say(b, room, name, W::Medium, 12.0, ink, Align2::LEFT_CENTER, s)
            .map(|p| Rect::from_x_y_ranges(p.rect.x_range(), r.name.y_range()));
    }
    if let (false, Some(l2)) = (look.open, r.line2) {
        let room = Rect::from_min_max(l2.min, pos2(first, l2.bottom()));
        let c = Align2::LEFT_CENTER;
        let _ = say(b, room, line2, W::Regular, 11.0, face.ink, c, s);
    }
    for (i, (key, on)) in keys.into_iter().enumerate() {
        let hot = look.hot == Some(key);
        paint_button(b, r.keys[i].center(), key, shown(on), hot, face, s);
    }
    (r, letters)
}

/// What key `key` lights in on a header: its colour and the glyph on it.
fn lights(key: Key, d: &Desk, face: Face, s: &Style) -> (Color32, Color32) {
    let (c, ink) = match key {
        Key::Mute => {
            let c = crate::views::owner_look::mute_fill(face.ink, d.badge_mute);
            (c, d.badge_ink)
        }
        Key::Solo => (d.badge_solo, d.badge_ink),
        Key::Arm => (s.t.danger, s.t.primary_ink),
        Key::Auto => (d.badge_auto, d.badge_ink),
    };
    let c = ensure_contrast(c, face.fill, 3.0);
    let ink = match key {
        Key::Arm => ink,
        _ => ensure_contrast(ink, c, 4.5),
    };
    (c, ink)
}

/// One button about its centre `c`.
fn paint_button(b: &mut Brush, c: Pos2, key: Key, what: Button, hot: bool, face: Face, s: &Style) {
    let k = s.k;
    let glyph = |b: &mut Brush, ink: Color32| match key {
        Key::Mute | Key::Solo => {
            let letter = if key == Key::Mute { "M" } else { "S" };
            let w = match what {
                Button::Glyph => W::Regular,
                _ => W::SemiBold,
            };
            let at = Rect::from_center_size(c, vec2(BADGE * k, BADGE * k));
            let _ = say(b, at, letter, w, 11.0, ink, Align2::CENTER_CENTER, s);
        }
        Key::Arm => b.dot(c, 3.5 * k, ink),
        Key::Auto => curve(b, c, ink, k),
    };
    match what {
        Button::Hidden => {}
        Button::Glyph => glyph(b, if hot { face.text } else { face.ink }),
        Button::Lit | Button::Badge => {
            let d = desk_tokens::of(&s.t);
            let (fill, ink) = lights(key, &d, face, s);
            if key == Key::Arm {
                b.dot(c, 6.5 * k, ink);
                b.dot(c, 5.0 * k, fill);
            } else if what == Button::Lit {
                glyph(b, ensure_contrast(fill, face.fill, 4.5));
            } else {
                let at = Rect::from_center_size(c, vec2(BADGE * k, BADGE * k));
                b.rrect(b.snap_rect(at), 3.0 * k, Fill::Solid(fill));
                glyph(b, ink);
            }
        }
    }
}

/// The automation's glyph: a step that rises smoothly, 10 × 6, 1.6 thick.
pub fn curve(b: &mut Brush, c: Pos2, ink: Color32, k: f32) {
    const STEP: [(f32, f32); 8] = [
        (-5.0, 3.0),
        (-2.9, 3.0),
        (-1.9, 2.5),
        (-1.1, 1.4),
        (1.1, -1.4),
        (1.9, -2.5),
        (2.9, -3.0),
        (5.0, -3.0),
    ];
    let pts = STEP.map(|(x, y)| c + vec2(x, y) * k);
    b.polyline(&pts, 1.6 * k, ink);
}

/// "More": three dots.
fn dots(b: &mut Brush, c: Pos2, ink: Color32, k: f32) {
    for d in [-3.5, 0.0, 3.5] {
        b.circle(c + vec2(d * k, 0.0), 1.1 * k, Fill::Solid(ink));
    }
}

/// The level at a header's right edge, 0…1: nothing at rest.
pub fn meter(b: &mut Brush, m: Rect, level: f32, on: Color32, s: &Style) {
    if level <= 0.0 || look::now().meters == look::HeadMeters::Off {
        return;
    }
    let ink = ensure_contrast(desk_tokens::of(&s.t).meter_header, on, 3.0);
    let h = m.height() * level.clamp(0.0, 1.0);
    let lit = Rect::from_min_max(pos2(m.left(), m.bottom() - h), m.max);
    b.rect(b.snap_rect(lit), Fill::Solid(ink));
}

/// Where the mark of a track that went over full scale is: the meter's head.
pub fn over_rect(m: Rect, k: f32) -> Rect {
    Rect::from_min_max(m.min, pos2(m.right(), m.top() + 2.0 * k))
}

/// That mark: 2 pt of record red in a 1-pt ring, until it is clicked.
fn over(b: &mut Brush, at: Rect, s: &Style) {
    let at = b.snap_rect(at);
    b.rect(at.expand(s.k), Fill::Solid(s.t.primary_ink));
    b.rect(at, Fill::Solid(s.t.danger));
}

/// What the pointer brings over the lanes: a linked clip's copies and a cut name whole,
/// with the pointer on the clip's strip; a curve's value, with it on the curve's clip.
pub fn pills(
    b: &mut Brush,
    app: &crate::app::CantusApp,
    hover: Option<super::Hit>,
    pointer: Option<Pos2>,
    lanes: Rect,
    s: &Style,
) {
    let v = &app.arrangement;
    let (Some(h), Some(at)) = (hover, pointer) else {
        return;
    };
    if !look::calm() || v.drag.is_some() || v.audio_dragging() {
        return;
    }
    let r = (h.track, h.clip);
    let Some(c) = crate::clips::clip_of(app.project(), r) else {
        return;
    };
    let k = s.k;
    let strip = clip::strip_h(h.body, k);
    let under = pos2(
        h.body.left().max(lanes.left()) + 6.0 * k,
        h.body.top() + strip.max(0.0) + 4.0 * k,
    );
    if at.y <= h.body.top() + strip {
        let copies = cantus_core::links::siblings(app.project(), r).len();
        if c.link.is_some() && copies > 0 {
            let words = crate::i18n::tf("arrange_look.copies", &[("n", &(copies + 1))]);
            clip::pill(b, under, &words, lanes, s);
            return;
        }
        if h.cut {
            clip::pill(b, under, &c.name, lanes, s);
            return;
        }
    }
    // (At the close zoom each point says its own.)
    let close = super::clip_content::Zoom::of(v.px_per_beat) == super::clip_content::Zoom::Close;
    if c.automation.is_some() && v.auto.dragging().is_none() && !close {
        let mine = |d: &&super::autolanes::Drawn| (d.track, d.clip) == r;
        if let Some(d) = v.auto.drawn.iter().find(mine) {
            clip::curve_value(b, app, d, at, lanes, s);
        }
    }
}

/// The comps' names over their windows: a click opens their menu.
pub fn comp_input(app: &mut crate::app::CantusApp, ui: &mut egui::Ui) {
    use crate::kit::hint::{self, Caps};
    let chips = std::mem::take(&mut app.arrangement.comp_chips);
    for c in &chips {
        if c.rect.width() <= 0.0 || c.rect.height() <= 0.0 {
            continue;
        }
        // r48:kits — by its passage: a track may have several.
        let id = ui.id().with(("arr-comp", c.track.0, c.clip.0));
        let resp = ui.interact(c.rect, id, egui::Sense::click());
        if resp.hovered() {
            let tip = super::chrome::word("arrange_look.comp.tip");
            let caps = Caps {
                menu: true,
                ..Caps::NONE
            };
            hint::set_text(ui.ctx(), tip, "", caps);
        }
        egui::Popup::menu(&resp)
            .frame(super::chrome::menu_frame())
            .show_fit(|ui| super::comp::comp_menu(app, ui, c.track));
    }
    app.arrangement.comp_chips = chips;
}

/// An automation lane's calm header: the theme's automation edge, the parameter, whose it
/// is; its mode where it writes, and under the pointer its mode, its value and the close ×.
#[allow(clippy::too_many_arguments)]
pub fn lane_header(
    b: &mut Brush,
    band: Rect,
    chip: Rect,
    close: Rect,
    indent: f32,
    (what, place): (&str, &str),
    value: &str,
    (mode, writes, ink): (&str, bool, Color32),
    hot: bool,
    s: &Style,
) {
    let k = s.k;
    let touched = touch(false, hot);
    let face = ground(b, band, None, s.t.auto, touched, s);
    let left = band.left() + indent + TEXT_X * k;
    let mut right = band.right() - 8.0 * k;
    if hot || writes {
        let c = if writes {
            ensure_contrast(ink, face.fill, 4.5)
        } else {
            face.ink
        };
        let a = Align2::CENTER_CENTER;
        let _ = say(b, chip, mode, W::SemiBold, 9.0, c, a, s);
        right = chip.left() - 4.0 * k;
    }
    if hot {
        let (c, d) = (close.center(), 3.0 * k);
        for flip in [1.0, -1.0] {
            let (from, to) = (c + vec2(-d, -d * flip), c + vec2(d, d * flip));
            b.segment(from, to, 1.2 * k, face.ink, true);
        }
        right = close.left() - 4.0 * k;
        let w = super::slate::width(b.ctx(), value, W::Regular, 11.0, s);
        if right - w > left + 40.0 * k {
            let at =
                Rect::from_min_max(pos2(right - w - k, band.top()), pos2(right, band.bottom()));
            let a = Align2::RIGHT_CENTER;
            let _ = say(b, at, value, W::Regular, 11.0, face.ink, a, s);
            right -= w + 6.0 * k;
        }
    }
    let mid = band.center().y;
    let two = band.height() >= 34.0 * k;
    let line = |y: f32| {
        Rect::from_min_max(
            pos2(left, y - 8.0 * k),
            pos2(right.max(left + 4.0 * k), y + 8.0 * k),
        )
    };
    let l = Align2::LEFT_CENTER;
    let first = line(if two { mid - 7.0 * k } else { mid });
    let _ = say(b, first, what, W::Medium, 12.0, face.text, l, s);
    if two {
        let _ = say(
            b,
            line(mid + 7.0 * k),
            place,
            W::Regular,
            11.0,
            face.ink,
            l,
            s,
        );
    }
}

#[cfg(test)]
#[path = "arrangement_calm_tests.rs"]
mod tests;
