//! r39:el-arrange — painting a track header, a folder's row and the add-track row (the
//! measures are `arrangement_head.rs`'s and the sheets').

use super::{body, rects, stripe, wash, words, Key, Rects, Width, KEYS, TOKENS};
use crate::kit::color::ensure_contrast;
use crate::kit::{Brush, Fill, Style};
use crate::views::arrangement::slate::{Ink, W};
use cantus_core::Track;
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect};

/// What a track header shows beyond its track.
#[derive(Copy, Clone, Debug, Default)]
pub struct Look {
    pub selected: bool,
    pub hovered: bool,
    /// The key under the pointer.
    pub hot: Option<Key>,
    pub silenced: bool,
    pub renaming: bool,
    pub drop_above: bool,
    pub divider: bool,
    /// The track's level, 0…1, and whether the song plays.
    pub level: f32,
    /// In a folder: its depth and the folder's colour.
    pub depth: usize,
    pub folder: Option<Color32>,
    /// It has automation lanes, shown or hidden.
    pub lanes: bool,
    pub lanes_open: bool,
    /// The input's level while armed, 0…1.
    pub input: f32,
    /// r48:arrange — the pointer is where "more" is; the track went over full scale and
    /// nobody has said so yet (the calm dress's).
    pub more: bool,
    pub over: bool,
}

/// How many keys a header of `w` carries.
pub fn keys_of(w: Width) -> usize {
    if w == Width::Narrow {
        2
    } else {
        4
    }
}

/// Where a header's parts that answer a click of their own were drawn.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct Drawn {
    /// The name's letters: a click there renames.
    pub letters: Option<Rect>,
    /// r50:notes — the mark that names whose notes it takes: a click there opens the list.
    pub from: Option<Rect>,
}

/// Paint one track header; returns where its name and its source's mark are.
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
) -> Drawn {
    // r48:arrange — the calm dress (ADR 0186).
    if super::super::look::calm() {
        return super::super::calm::track(
            b,
            r,
            tr,
            number,
            line2,
            from,
            level_text,
            inserts,
            frozen_word,
            look,
            s,
        );
    }
    let ink = Ink::of(s);
    let k = s.k;
    b.register(r.row, "track_header", TOKENS, &[]);
    let hue = crate::theme::track_color(tr.color);
    body(
        b,
        r.row,
        &ink,
        look.selected.then_some(hue),
        look.depth > 0,
        look.hovered,
    );
    let quiet = tr.muted || look.silenced;
    // Round 43, `polish` (the look plan): the header is the track's colour tile, as the
    // desk's head — FL's coloured headers, where the user's colour lives; the clips beside it
    // stay calmer. Up to the meter; weaker while muted or silenced, stronger chosen. A child
    // of a folder keeps its folder's stripe and its own bar.
    let tile = (look.folder.is_none()).then(|| {
        let share = if tr.muted {
            0.22
        } else if look.selected {
            0.62
        } else if look.silenced {
            0.30
        } else {
            0.46
        };
        let r = Rect::from_min_max(r.row.min, pos2(r.meter.left() - 3.0 * k, r.row.bottom()));
        (b.snap_rect(r), Ink::to(ink.surface, hue, share))
    });
    if let Some((tr_rect, c)) = tile {
        b.rect(tr_rect, Fill::Solid(c));
        // Its top edge catches the light, its foot in shade, as the body's.
        b.hline(
            tr_rect.left(),
            tr_rect.right(),
            tr_rect.top() + 0.5 * b.px(),
            b.px(),
            Ink::to(c, ink.ink1, 0.14),
        );
    }
    let on = |c: Color32| tile.map_or(c, |t| ensure_contrast(c, t.1, 4.5));
    if tile.is_none() && !tr.muted {
        wash(b, r.row, ink.stripe(hue, look.selected), k);
    }
    // The stripe: the folder's continues at x 0 for a child, its own a 2-px bar at the indent.
    match look.folder {
        Some(fh) => {
            stripe(b, r.row, ink.tint(fh, ink.stripe_rest() * 0.8), k);
            let x = r.row.left() + 12.0 * k * look.depth as f32 + 2.0 * k;
            let bar = Rect::from_min_max(
                pos2(x, r.row.top() + 4.0 * k),
                pos2(x + 2.0 * k, r.row.bottom() - 5.0 * k),
            );
            let own = if tr.muted {
                ink.ink4
            } else {
                ink.stripe(hue, look.selected)
            };
            b.rect(b.snap_rect(bar), Fill::Solid(own));
        }
        None if tile.is_some() => {}
        None => {
            let c = if tr.muted {
                ink.ink4
            } else {
                ink.stripe(hue, look.selected)
            };
            stripe(b, r.row, c, k);
        }
    }
    if tr.armed {
        b.vline(
            r.row.left() + 3.5 * k,
            r.row.top(),
            r.row.bottom(),
            b.px(),
            Ink::a(ink.rec, 0.7),
        );
    }
    // The number, right-aligned at x 24.
    let num_ink = on(if look.selected { ink.ink2 } else { ink.ink3 });
    words(
        b,
        r.number,
        number,
        W::Regular,
        10.0,
        num_ink,
        Align2::RIGHT_CENTER,
        s,
    );
    // The name.
    let (mut letters, mut source) = (None, None);
    if !look.renaming {
        let (w, c) = if quiet {
            (W::Regular, ink.ink3)
        } else if look.selected {
            (W::Medium, ink.ink1)
        } else {
            (W::Regular, ink.ink1)
        };
        letters = words(b, r.name, &tr.name, w, 12.0, on(c), Align2::LEFT_CENTER, s)
            .map(|p| Rect::from_x_y_ranges(p.x_range(), r.name.y_range()));
    }
    // Line 2.
    if let Some(l2) = r.line2 {
        let c = on(if look.selected { ink.ink2 } else { ink.ink3 });
        let mut x = l2.left();
        if tr.frozen.is_some() {
            let w = super::super::slate::width(b.ctx(), frozen_word, W::SemiBold, 10.0, s);
            let tag = Rect::from_min_size(
                pos2(x, l2.center().y - 6.5 * k),
                vec2(w + 8.0 * k, 13.0 * k),
            );
            b.rrect(tag, s.r(3.0), Fill::Solid(Ink::a(ink.accent, 0.18)));
            words(
                b,
                tag,
                frozen_word,
                W::SemiBold,
                10.0,
                ink.accent,
                Align2::CENTER_CENTER,
                s,
            );
            x = tag.right() + 6.0 * k;
        }
        // A wide header shows the level at line 2's right.
        let wide = r.row.width() >= 260.0 * k && r.level.is_none();
        let mut l2 = l2;
        if wide {
            let vr = Rect::from_min_max(pos2(l2.right() - 48.0 * k, l2.top()), l2.max);
            words(
                b,
                vr,
                level_text,
                W::Regular,
                11.0,
                on(ink.ink3),
                Align2::RIGHT_CENTER,
                s,
            );
            l2.max.x = vr.left() - 4.0 * k;
        }
        let armed = tr.armed && tr.input.is_some();
        let text_c = if armed { on(ink.ink2) } else { c };
        let mut room = Rect::from_min_max(pos2(x, l2.top()), l2.max);
        if !from.is_empty() {
            let ground = tile.map_or(ink.surface, |t| t.1);
            (room, source) = notes_mark(b, room, line2, from, ground, s); // r50:notes
        }
        let used = words(
            b,
            room,
            line2,
            W::Regular,
            11.0,
            text_c,
            Align2::LEFT_CENTER,
            s,
        );
        if armed {
            let after = source.map_or(used.map_or(x, |u| u.right()), |m: Rect| m.right());
            let mx = after + 6.0 * k;
            let m = Rect::from_min_size(pos2(mx, l2.center().y - 1.5 * k), vec2(48.0 * k, 3.0 * k));
            if m.right() <= l2.right() {
                b.rect(
                    b.snap_rect(m),
                    Fill::Solid(Ink::to(ink.surface, ink.edge, 0.55)),
                );
                let f = Rect::from_min_size(
                    m.min,
                    vec2(m.width() * look.input.clamp(0.0, 1.0), m.height()),
                );
                b.rect(b.snap_rect(f), Fill::Solid(ink.play));
            }
        }
    }
    // Line 3: the level as a slider and its value.
    if let Some(lv) = r.level {
        let val_w = 44.0 * k;
        let groove = Rect::from_min_max(
            pos2(lv.left(), lv.center().y - 1.0 * k),
            pos2(lv.right() - val_w - 6.0 * k, lv.center().y + 1.0 * k),
        );
        b.rect(b.snap_rect(groove), Fill::Solid(Ink::a(ink.ink4, 0.6)));
        // 0 dB at 75 % of the groove, −60 at its start, +6 at its end.
        let pos = ((tr.gain_db + 60.0) / 66.0).clamp(0.0, 1.0);
        let x = groove.left() + groove.width() * pos;
        let fill = Rect::from_min_max(groove.min, pos2(x, groove.bottom()));
        b.rect(b.snap_rect(fill), Fill::Solid(Ink::a(ink.ink3, 0.75)));
        b.circle(pos2(x, groove.center().y), 4.0 * k, Fill::Solid(ink.edge));
        b.circle(pos2(x, groove.center().y), 3.0 * k, Fill::Solid(ink.raised));
        let vr = Rect::from_min_max(pos2(lv.right() - val_w, lv.top()), lv.max);
        words(
            b,
            vr,
            level_text,
            W::Regular,
            11.0,
            ink.ink2,
            Align2::RIGHT_CENTER,
            s,
        );
    }
    if let Some(ins) = r.inserts {
        words(
            b,
            ins,
            inserts,
            W::Regular,
            10.0,
            on(ink.ink3),
            Align2::LEFT_CENTER,
            s,
        );
    }
    keys(b, r, tr, look, &ink, s);
    meter(b, r.meter, look.level, &ink, s);
    edges(b, r.row, look, s);
    Drawn {
        letters,
        from: source,
    }
}

/// r50:notes — the mark that names the track's source after the words of line 2 (`line2`),
/// on `ground`: what is left of `room` for those words, and where the mark is.
pub fn notes_mark(
    b: &mut Brush,
    room: Rect,
    line2: &str,
    from: &str,
    ground: Color32,
    s: &Style,
) -> (Rect, Option<Rect>) {
    use crate::views::notes_from;
    let words = match line2 {
        "" => 0.0,
        w => super::super::slate::width(b.ctx(), w, W::Regular, 11.0, s) + 1.0,
    };
    let mark = notes_from::mark_width(b.ctx(), from, s);
    let (left, at) = notes_from::share(room, words, mark, s.k);
    if let Some(at) = at {
        notes_from::mark(b, at, from, ground, s);
    }
    (left, at)
}

/// r48:arrange — a calm header's level on a tall row: a groove, its handle and its value.
pub fn level_line(
    b: &mut Brush,
    lv: Rect,
    gain_db: f32,
    text: &str,
    face: crate::kit::desk_tokens::Face,
    s: &Style,
) {
    let k = s.k;
    let val_w = 44.0 * k;
    let y = lv.center().y;
    let groove = Rect::from_min_max(
        pos2(lv.left(), y - 1.0 * k),
        pos2(lv.right() - val_w - 6.0 * k, y + 1.0 * k),
    );
    if groove.width() > 8.0 * k {
        let soft = crate::kit::color::mix(face.fill, face.ink, 0.35);
        b.rect(b.snap_rect(groove), Fill::Solid(soft));
        // 0 dB at nine tenths of the groove, −60 at its start, +6 at its end.
        let x = groove.left() + groove.width() * ((gain_db + 60.0) / 66.0).clamp(0.0, 1.0);
        let fill = Rect::from_min_max(groove.min, pos2(x, groove.bottom()));
        b.rect(b.snap_rect(fill), Fill::Solid(face.ink));
        b.circle(pos2(x, y), 3.0 * k, Fill::Solid(face.text));
    }
    let vr = Rect::from_min_max(pos2(lv.right() - val_w, lv.top()), lv.max);
    let a = Align2::RIGHT_CENTER;
    words(b, vr, text, W::Regular, 11.0, face.ink, a, s);
}

/// The drop line of a header being moved, and the resize line on its foot.
pub(in crate::views::arrangement) fn edges(b: &mut Brush, row: Rect, look: Look, s: &Style) {
    let ink = &Ink::of(s);
    if look.drop_above {
        b.hline(row.left(), row.right(), row.top(), 2.0 * s.k, ink.accent);
    }
    if look.divider {
        b.hline(
            row.left(),
            row.right(),
            row.bottom() - 0.5 * s.k,
            2.0 * s.k,
            ink.accent,
        );
        let c = pos2(row.center().x, row.bottom());
        for d in [-4.0, 0.0, 4.0] {
            b.circle(c + vec2(d * s.k, 0.0), 1.1 * s.k, Fill::Solid(ink.ink1));
        }
    }
}

/// The meter: a groove at rest, the level in the meter's greens while it sounds.
pub fn meter(b: &mut Brush, m: Rect, level: f32, ink: &Ink, _s: &Style) {
    // Round 43, `polish`: recessed — its left wall in shade, its right catching the light.
    let well = b.snap_rect(m);
    b.rect(well, Fill::Solid(Ink::to(ink.surface, ink.edge, 0.62)));
    b.vline(
        well.left() + 0.5 * b.px(),
        well.top(),
        well.bottom(),
        b.px(),
        Ink::to(ink.surface, ink.edge, 0.85),
    );
    b.vline(
        well.right() + 0.5 * b.px(),
        well.top(),
        well.bottom(),
        b.px(),
        Ink::to(ink.surface, ink.ink1, 0.08),
    );
    if level > 0.0 {
        let h = m.height() * level.clamp(0.0, 1.0);
        let lit = Rect::from_min_max(pos2(m.left(), m.bottom() - h), m.max);
        b.rect(b.snap_rect(lit), Fill::Solid(ink.meter_lo));
        let mid = m.bottom() - m.height() * 0.72;
        if lit.top() < mid {
            let top = Rect::from_min_max(lit.min, pos2(m.right(), mid));
            b.rect(b.snap_rect(top), Fill::Solid(ink.meter_mid));
        }
    }
}

/// Whether key `key` is engaged on `tr`.
pub fn engaged(tr: &Track, key: Key, look: Look) -> bool {
    match key {
        Key::Mute => tr.muted,
        Key::Solo => tr.soloed,
        Key::Arm => tr.armed,
        Key::Auto => look.lanes && look.lanes_open,
    }
}

/// The keys: letters at rest, one well under the pointer, the engaged one lit.
fn keys(b: &mut Brush, r: &Rects, tr: &Track, look: Look, ink: &Ink, s: &Style) {
    let k = s.k;
    // Round 43, `polish`: the keys' well always there, recessed — quiet at rest (half
    // sunk into the header), whole under the pointer; letters no longer float loose.
    {
        let (edge, well) = if look.hovered {
            (ink.edge, ink.well)
        } else {
            (
                Ink::to(ink.surface, ink.edge, 0.55),
                Ink::to(ink.surface, ink.well, 0.45),
            )
        };
        b.rrect(r.well, s.r(3.0), Fill::Solid(edge));
        b.rrect(r.well.shrink(b.px()), s.r(3.0), Fill::Solid(well));
        // Its lip catches the light along the foot.
        b.hline(
            r.well.left() + s.r(3.0),
            r.well.right() - s.r(3.0),
            r.well.bottom() + 0.5 * b.px(),
            b.px(),
            Ink::to(ink.surface, ink.ink1, 0.08),
        );
    }
    // The keys' dividers: faint at rest, the edge under the pointer.
    for i in 1..r.n {
        let x = r.keys[i].left();
        b.vline(
            x,
            r.well.top() + 3.0 * k,
            r.well.bottom() - 3.0 * k,
            b.px(),
            if look.hovered {
                ink.edge
            } else {
                Ink::to(ink.surface, ink.edge, 0.45)
            },
        );
    }
    if look.hovered {
        // "More": three dots.
        for d in [-3.5, 0.0, 3.5] {
            b.circle(
                r.more.center() + vec2(d * k, 0.0),
                1.1 * k,
                Fill::Solid(ink.ink2),
            );
        }
    }
    for (i, key) in KEYS.iter().copied().enumerate().take(r.n) {
        let kr = r.keys[i];
        let on = engaged(tr, key, look);
        let hot = look.hot == Some(key);
        let rest = if look.hovered || hot {
            ink.ink2
        } else {
            ink.ink3
        };
        let rest = if hot { ink.ink1 } else { rest };
        match key {
            Key::Mute | Key::Solo => {
                let letter = if key == Key::Mute { "M" } else { "S" };
                let pill_c = if key == Key::Mute { ink.ink2 } else { ink.solo };
                if on {
                    // Lit: the key's colour, lighter at its top.
                    let lit = crate::kit::color::shade(pill_c, 0.08);
                    b.rrect(
                        kr.shrink(2.0 * k),
                        s.r(2.0),
                        Fill::Stops(&[(0.0, lit), (1.0, pill_c)]),
                    );
                    words(
                        b,
                        kr,
                        letter,
                        W::SemiBold,
                        10.0,
                        ink.base,
                        Align2::CENTER_CENTER,
                        s,
                    );
                } else {
                    if key == Key::Mute && look.silenced {
                        b.rrect_stroke(kr.shrink(2.5 * k), s.r(2.0), b.px(), Ink::a(ink.solo, 0.7));
                    }
                    words(
                        b,
                        kr,
                        letter,
                        W::SemiBold,
                        10.0,
                        rest,
                        Align2::CENTER_CENTER,
                        s,
                    );
                }
            }
            Key::Arm => {
                if on {
                    b.rrect(
                        kr.shrink(2.0 * k),
                        s.r(2.0),
                        Fill::Solid(Ink::to(ink.well, ink.rec, 0.24)),
                    );
                    b.circle(kr.center(), 3.8 * k, Fill::Solid(ink.rec));
                } else {
                    let c = if look.hovered {
                        rest
                    } else {
                        Ink::a(ink.ink3, 0.7)
                    };
                    b.circle(kr.center(), 3.2 * k, Fill::Solid(c));
                }
            }
            Key::Auto => {
                let c = if on {
                    b.rrect(
                        kr.shrink(2.0 * k),
                        s.r(2.0),
                        Fill::Solid(Ink::to(ink.well, ink.auto, 0.24)),
                    );
                    ink.auto
                } else if look.lanes {
                    Ink::a(ink.auto, 0.75)
                } else if look.hovered {
                    rest
                } else {
                    ink.ink4
                };
                envelope(b, kr.shrink2(vec2(4.5 * k, 4.5 * k)), c, k);
            }
        }
    }
}

/// The automation envelope glyph: a rise, a hold, a fall.
pub fn envelope(b: &mut Brush, r: Rect, c: Color32, k: f32) {
    let pts = [
        pos2(r.left(), r.bottom()),
        pos2(r.left() + r.width() * 0.4, r.top()),
        pos2(r.right(), r.top() + r.height() * 0.35),
    ];
    b.polyline(&pts, 1.3 * k, c);
}

/// A folder's chevron: right when closed, down when open.
pub fn chevron(b: &mut Brush, c: Pos2, open: bool, ink: Color32, k: f32) {
    let d = 3.0 * k;
    let pts = if open {
        [
            c + vec2(-d, -d * 0.5),
            c + vec2(0.0, d * 0.5),
            c + vec2(d, -d * 0.5),
        ]
    } else {
        [
            c + vec2(-d * 0.5, -d),
            c + vec2(d * 0.5, 0.0),
            c + vec2(-d * 0.5, d),
        ]
    };
    b.polyline(&pts, 1.3 * k, ink);
}

/// What a folder's row shows.
#[derive(Copy, Clone, Debug, Default)]
pub struct FolderLook {
    pub open: bool,
    pub selected: bool,
    pub hovered: bool,
    pub hot: Option<Key>,
    pub muted: bool,
    pub soloed: bool,
    pub renaming: bool,
}

/// A folder's row: its stripe, the chevron in the number's place, a Medium name, M S;
/// closed, its summary on line 2. Returns the name's letters.
#[allow(clippy::too_many_arguments)]
pub fn folder(
    b: &mut Brush,
    row: Rect,
    name: &str,
    hue: Color32,
    line2: &str,
    look: FolderLook,
    s: &Style,
) -> (Rects, Option<Rect>) {
    if super::super::look::calm() {
        return super::super::calm::folder(b, row, name, hue, line2, look, s); // r48:arrange
    }
    let ink = Ink::of(s);
    let k = s.k;
    let r = rects(row, 0, 2, false, s);
    b.register(row, "folder_header", TOKENS, &[]);
    body(
        b,
        row,
        &ink,
        look.selected.then_some(hue),
        false,
        look.hovered,
    );
    let c = if look.muted {
        ink.ink4
    } else {
        ink.stripe(hue, look.selected)
    };
    stripe(b, row, c, k);
    chevron(
        b,
        pos2(r.number.right() - 4.0 * k, r.number.center().y),
        look.open,
        ink.ink2,
        k,
    );
    let mut letters = None;
    if !look.renaming {
        let c = if look.muted { ink.ink3 } else { ink.ink1 };
        letters = words(b, r.name, name, W::Medium, 12.0, c, Align2::LEFT_CENTER, s)
            .map(|p| Rect::from_x_y_ranges(p.x_range(), r.name.y_range()));
    }
    if let (false, Some(l2)) = (look.open, r.line2) {
        words(
            b,
            l2,
            line2,
            W::Regular,
            11.0,
            ink.ink3,
            Align2::LEFT_CENTER,
            s,
        );
    }
    // M S, as a track's.
    if look.hovered {
        b.rrect(r.well, s.r(3.0), Fill::Solid(ink.edge));
        b.rrect(r.well.shrink(b.px()), s.r(3.0), Fill::Solid(ink.well));
        b.vline(
            r.keys[1].left(),
            r.well.top() + 3.0 * k,
            r.well.bottom() - 3.0 * k,
            b.px(),
            ink.edge,
        );
    }
    // r40:look — a muted track's M lit as the strip's: the accent, or grey by the setting.
    let mute = crate::views::owner_look::mute_fill(ink.ink2, s.t.highlight);
    for (i, (letter, on, pill)) in [("M", look.muted, mute), ("S", look.soloed, ink.solo)]
        .into_iter()
        .enumerate()
    {
        let kr = r.keys[i];
        let hot = look.hot == Some(if i == 0 { Key::Mute } else { Key::Solo });
        if on {
            b.rrect(kr.shrink(2.0 * k), s.r(2.0), Fill::Solid(pill));
            words(
                b,
                kr,
                letter,
                W::SemiBold,
                10.0,
                ink.base,
                Align2::CENTER_CENTER,
                s,
            );
        } else {
            let c = if hot {
                ink.ink1
            } else if look.hovered {
                ink.ink2
            } else {
                ink.ink3
            };
            words(
                b,
                kr,
                letter,
                W::SemiBold,
                10.0,
                c,
                Align2::CENTER_CENTER,
                s,
            );
        }
    }
    (r, letters)
}

/// The pitch of the padded rows under the add-track row (round 43, the owner's pick of
/// FL's padded playlist): a track's own, or the default row's before any.
pub fn pad_pitch(first: Option<f32>, s: &Style) -> f32 {
    first.filter(|h| *h >= 8.0).unwrap_or(s.s(super::ROW))
}

/// The shade over every other padded row, in the headers and the lanes alike.
pub fn pad_shade(s: &Style) -> Color32 {
    Ink::a(Ink::of(s).gutter, 0.18)
}

/// A padded header row (round 43): the add row's plate, every other a step deeper, the
/// number the next track would take in its place (ink 3, as a track's), a foot under it.
pub fn pad_row(b: &mut Brush, row: Rect, number: &str, odd: bool, s: &Style) {
    let ink = Ink::of(s);
    b.rect(
        b.snap_rect(row),
        Fill::Solid(Ink::to(ink.surface, ink.base, 0.55)),
    );
    if odd {
        b.rect(b.snap_rect(row), Fill::Solid(pad_shade(s)));
    }
    let r = rects(row, 0, 1, false, s); // one key: `rects` lays out at least one
    words(
        b,
        r.number,
        number,
        W::Regular,
        10.0,
        ink.ink3,
        Align2::RIGHT_CENTER,
        s,
    );
    b.hline(
        row.left(),
        row.right(),
        row.bottom() - 0.5 * b.px(),
        b.px(),
        Ink::to(ink.base, ink.gutter, 0.55),
    );
}

/// The add-track row: a plus and "Add track"; under the pointer a well and its key.
pub fn add_row(b: &mut Brush, row: Rect, label: &str, key: &str, hover: bool, s: &Style) {
    let ink = Ink::of(s);
    let k = s.k;
    b.register(row, "add_track", TOKENS, &[]);
    b.rect(
        b.snap_rect(row),
        Fill::Solid(Ink::to(ink.surface, ink.base, 0.55)),
    );
    let (fg, plus_c) = if hover {
        let w = row.shrink2(vec2(8.0 * k, 5.0 * k));
        b.rrect(w, s.r(3.0), Fill::Solid(ink.well_hi));
        (ink.ink1, ink.ink1)
    } else {
        (ink.ink3, ink.ink3)
    };
    let c = pos2(row.left() + 22.0 * k, row.center().y);
    b.hline(c.x - 4.0 * k, c.x + 4.0 * k, c.y, 1.2 * k, plus_c);
    b.vline(c.x, c.y - 4.0 * k, c.y + 4.0 * k, 1.2 * k, plus_c);
    let text = Rect::from_min_max(
        pos2(row.left() + 32.0 * k, row.top()),
        pos2(row.right() - 50.0 * k, row.bottom()),
    );
    words(b, text, label, W::Regular, 11.0, fg, Align2::LEFT_CENTER, s);
    if hover {
        let kr = Rect::from_min_max(
            pos2(row.right() - 56.0 * k, row.top()),
            pos2(row.right() - 14.0 * k, row.bottom()),
        );
        words(
            b,
            kr,
            key,
            W::Medium,
            9.0,
            ink.ink3,
            Align2::RIGHT_CENTER,
            s,
        );
    }
}

/// Faint rows' ground below the last header.
pub fn below(b: &mut Brush, rect: Rect, s: &Style) {
    let ink = Ink::of(s);
    b.rect(b.snap_rect(rect), Fill::Solid(ink.surface));
}
