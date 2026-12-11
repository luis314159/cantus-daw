//! The calm drum grid's notes and lanes (round 48, ADR 0185): a note's velocity is the
//! height of its fill, in the colouring chosen (`kit::note_colours`); a ghost note is an
//! outline; a grace note a stroke before its note and a roll its ticks, as round 47 drew
//! them; the velocity lane shows the chosen row's notes alone, in that row's colour.

use super::super::{lanes, paint, Geo, SelSet};
use super::{Calm, Room};
use crate::kit::color::{mix, with_alpha};
use crate::kit::note_colours::{NoteColours, NoteSet, NoteStyle, GHOST};
use crate::kit::text::{self, Elide, Policy, Role, Text};
use crate::kit::tokens::Function;
use crate::kit::{Brush, Fill, Style, Tok};
use crate::views::drum_grid_groups::LaneKind;
use crate::views::drum_grid_paint::TechLook;
use crate::views::{beats_to_ticks, ticks_to_beats};
use cantus_core::play_profile::tech;
use cantus_core::{Clip, Note, NoteId, Ticks};
use egui::{pos2, vec2, Align2, Color32, Rect};

/// How far a note stands in from its row's edges, of the row's height (5 points of 40), and
/// from its time's, in points.
const INSET_Y: f32 = 5.0 / 40.0;
/// The room a letter takes at a note's foot, in points.
const LETTER_H: f32 = 14.0;
/// A roll's ticks stand this far in from the note's top and foot.
const TICK_IN: f32 = 6.0;

/// Where a note is drawn in the rect that answers for it (its row's full height).
pub fn drawn_rect(r: Rect, s: &Style) -> Rect {
    let y = (r.height() * INSET_Y).clamp(0.0, s.s(4.0));
    let x = s.s(1.0).min(r.width() * 0.25);
    let right = if r.width() > s.s(3.0) {
        r.right() - x
    } else {
        r.right()
    };
    let left = if r.width() > s.s(3.0) {
        r.left() + x
    } else {
        r.left()
    };
    Rect::from_min_max(pos2(left, r.top() + y), pos2(right, r.bottom() - y))
}

/// One note's body in `st`, its velocity `v` (0…127): what the grid and the settings'
/// pictures both draw. `k` scales the corners and edges (1 at 100 %).
pub fn body(b: &mut Brush, r: Rect, st: &NoteStyle, v: u8, s: &Style) {
    let px = b.px();
    let r = b.snap_rect(r);
    let share = f32::from(v.min(127)) / 127.0;
    if r.width() < 4.0 || r.height() < 4.0 {
        b.rect(r, Fill::Solid(st.fill));
        return;
    }
    let rad = s.r(3.0).min(r.height() * 0.25);
    b.rrect(r, rad, Fill::Solid(st.stroke));
    let inner = r.shrink(px);
    let rin = (rad - px).max(0.0);
    if st.solid {
        b.rrect(inner, rin, Fill::Solid(st.fill));
        // The velocity's meter at the foot.
        let w = r.width() - s.s(8.0);
        if w > s.s(4.0) && r.height() >= s.s(14.0) {
            let y = r.bottom() - s.s(5.0);
            let track = Rect::from_min_size(pos2(r.left() + s.s(4.0), y), vec2(w, s.s(2.0)));
            b.rrect(track, s.r(1.0), Fill::Solid(with_alpha(st.ink, 0.25)));
            let mut lit = track;
            lit.set_width((w * share).max(s.s(3.0)));
            b.rrect(lit, s.r(1.0), Fill::Solid(with_alpha(st.ink, 0.85)));
        }
        return;
    }
    b.rrect(inner, rin, Fill::Solid(st.well));
    let full = r.height();
    let h = (full * share).max(s.s(4.0)).min(full - px);
    let top = b.snap(r.bottom() - h).max(inner.top());
    let fill = Rect::from_min_max(pos2(inner.left(), top), inner.max);
    b.rrect(fill, s.r(2.0).min(rin.max(0.5)), Fill::Solid(st.fill));
    if let Some(edge) = st.edge {
        let eh = s.s(2.0).min(inner.height() * 0.25).max(px);
        let e = Rect::from_min_size(inner.min, vec2(inner.width(), eh));
        b.rrect(b.snap_rect(e), s.r(1.0), Fill::Solid(edge));
    }
}

/// A ghost note: its outline alone.
pub fn ghost(b: &mut Brush, r: Rect, c: Color32, s: &Style) {
    let r = b.snap_rect(r);
    if r.width() < 4.0 || r.height() < 4.0 {
        b.rect(r, Fill::Solid(with_alpha(c, 0.6)));
        return;
    }
    let w = s.s(1.25).max(b.px());
    b.rrect_stroke(r.shrink(w * 0.5), s.r(3.0), w, c);
}

/// A note that is not heard: an outline in the disabled ink — struck through (`by_hand`)
/// when it is the note that is muted, and not its row (ADR 0189).
fn muted(b: &mut Brush, r: Rect, by_hand: bool, s: &Style) {
    let r = b.snap_rect(r);
    let c = s.t.disabled;
    let w = b.px();
    if r.width() < 4.0 || r.height() < 4.0 {
        b.rect(r, Fill::Solid(with_alpha(c, 0.4)));
        return;
    }
    b.rrect(r, s.r(3.0), Fill::Solid(with_alpha(c, 0.12)));
    b.rrect_stroke(r.shrink(w * 0.5), s.r(3.0), w, c);
    if !by_hand {
        return;
    }
    let h = r.height().min(r.width()) * 0.28;
    let m = r.center();
    b.segment(
        pos2(m.x - h, m.y + h),
        pos2(m.x + h, m.y - h),
        s.s(1.2),
        c,
        true,
    );
}

/// What the notes are drawn with.
pub(in crate::views::piano_roll) struct Pass<'a> {
    pub sel: &'a SelSet,
    pub selected: &'a [NoteId],
    pub hover: Option<NoteId>,
    /// The track's colour (the marks of the techniques a kit's notes may carry).
    pub track: Color32,
}

/// The notes on screen; returns how many were drawn.
pub(in crate::views::piano_roll) fn notes(
    b: &mut Brush,
    geo: &Geo<'_>,
    clip: &Clip,
    calm: &Calm,
    pass: &Pass<'_>,
    s: &Style,
) -> usize {
    let g = geo.grid;
    let t = &s.t;
    b.register(
        g,
        "notes",
        &[
            Tok::HueSource,
            Tok::HueTone,
            Tok::HueDynamics,
            Tok::Highlight,
        ],
        &[],
    );
    let from = beats_to_ticks(geo.beats(g.left())) - Ticks::beats(64);
    let to = beats_to_ticks(geo.beats(g.right()));
    let first = clip.notes.partition_point(|n| n.start < from);
    let mut drawn = 0usize;
    let mut tech_ink: Option<paint::NoteInk> = None;
    // Each key's row looked up once, not once a note.
    let lanes: [Option<usize>; 128] = std::array::from_fn(|k| geo.axis.lane_of(k as u8));
    let near = g.expand(s.s(12.0));
    for n in &clip.notes[first..] {
        if n.start > to {
            break; // sorted by start
        }
        let Some(lane) = lanes[usize::from(n.pitch.min(127))] else {
            continue;
        };
        // `Geo::note_rect`, its row known.
        let (x0, x1) = (
            geo.x(ticks_to_beats(n.start)),
            geo.x(ticks_to_beats(n.end())),
        );
        let y0 = geo.y(lane as f32 + 1.0);
        let hit = Rect::from_min_max(
            pos2(x0, y0 + 1.0),
            pos2(x1.max(x0 + 2.0), y0 + geo.key_h - 1.0),
        );
        if n.end() < from || !hit.intersects(near) {
            continue;
        }
        let r = drawn_rect(hit, s);
        let chosen = calm.chosen == Some(lane);
        let f = geo.axis.family(lane);
        let st = calm.set.note(calm.colours, f, n.velocity, chosen);
        let picked = pass.sel.contains(pass.selected, n.id);
        if picked {
            let out = b.snap_rect(r).expand(s.s(2.0));
            b.rrect(out, s.r(4.5), Fill::Solid(t.text));
            b.rrect(
                b.snap_rect(r).expand(b.px()),
                s.r(3.5),
                Fill::Solid(t.row_black),
            );
        } else if pass.hover == Some(n.id) {
            let out = b.snap_rect(r).expand(b.px());
            b.rrect(out, s.r(4.0), Fill::Solid(mix(st.stroke, t.text, 0.7)));
        }
        let is_ghost = n.velocity < GHOST;
        let quiet = n.muted || geo.is_silent(n.pitch); // r48:kits
        if quiet {
            if picked {
                b.rrect(b.snap_rect(r), s.r(3.0), Fill::Solid(t.row_black));
            }
            muted(b, r, n.muted, s);
        } else if is_ghost {
            if picked || pass.hover == Some(n.id) {
                b.rrect(b.snap_rect(r), s.r(3.0), Fill::Solid(t.row_black));
            }
            ghost(b, r, calm.set.ghost(calm.colours, f, chosen), s);
        } else {
            body(b, r, &st, n.velocity, s);
        }
        drawn += 1;
        if r.width() < s.s(4.0) || r.height() < s.s(6.0) {
            continue;
        }
        if let Some(tq) = n.tech.as_ref() {
            let rest = rudiment(b, geo, r, n, tq, &st, s);
            if rest.iter().next().is_some() {
                let ink = tech_ink.get_or_insert_with(|| paint::NoteInk::of(pass.track, s));
                paint::tech_marks(b, r, &rest, ink, st.fill, s);
            }
        }
        letter(b, geo, r, n, lane, &st, is_ghost || quiet, s);
    }
    drawn
}

/// A note's rudiment in the look chosen (Settings ▸ *Rudiments*): its grace notes in the
/// note's own outline colour, a roll's ticks in its letters'. Returns the techniques left.
fn rudiment(
    b: &mut Brush,
    geo: &Geo<'_>,
    r: Rect,
    n: &Note,
    tq: &cantus_core::play_profile::NoteTech,
    st: &NoteStyle,
    s: &Style,
) -> cantus_core::play_profile::NoteTech {
    use cantus_core::rudiment;
    let Some((id, value)) = rudiment::of(Some(tq)) else {
        return *tq;
    };
    let look = TechLook::of(geo.tech_look);
    let step = geo.px_per_beat / f32::from(rudiment::roll_rate(value)).max(1.0);
    if id == tech::ROLL && look == TechLook::Heard && step >= s.s(2.5) {
        // A tick through the note at each stroke past the first, in the letters' ink.
        let share = f32::from(n.velocity) / 127.0;
        let filled = r.bottom() - r.height() * share;
        let (top, bottom) = (r.top() + s.s(TICK_IN), r.bottom() - s.s(TICK_IN));
        let ink = if filled > top + (bottom - top) * 0.5 {
            st.well_ink
        } else {
            st.ink
        };
        let w = s.s(1.0).max(b.px());
        let mut x = r.left() + step;
        while x < r.right() - s.s(1.0) {
            b.vline(b.snap_mid(x), top, bottom.max(top + 1.0), w, ink);
            x += step;
        }
    } else {
        // The graces stand on the grid in the note's own colour, plain; inside the note
        // (the score's sign) they take its letters'.
        let ink = if look == TechLook::Heard && id != tech::ROLL {
            st.stroke
        } else {
            st.ink
        };
        let _ = crate::views::drum_grid_paint::rudiment_on_note(
            b,
            r,
            tq,
            look,
            st.stroke,
            ink,
            geo.px_per_ms,
            geo.px_per_beat,
            s,
        );
    }
    tq.without(id)
}

/// The letters of a stroke past its piece's main one, on a folded piece's row: «AB», «PE»,
/// «AR», at the note's foot; whole or not at all.
#[allow(clippy::too_many_arguments)]
fn letter(
    b: &mut Brush,
    geo: &Geo<'_>,
    r: Rect,
    n: &Note,
    lane: usize,
    st: &NoteStyle,
    hollow: bool,
    s: &Style,
) {
    let Some(g) = geo.axis.group(lane).filter(|g| g.kind == LaneKind::Folded) else {
        return;
    };
    let Some(stroke) = g
        .stroke(n.pitch)
        .filter(|k| k.index > 0 && !k.mark.is_empty())
    else {
        return;
    };
    let h = s.s(LETTER_H).min(r.height());
    let filled = r.height() * f32::from(n.velocity) / 127.0;
    let ink = if hollow {
        crate::kit::color::ensure_contrast(s.t.text_dim, s.t.row_white, 4.5)
    } else if st.solid || filled >= h {
        st.ink
    } else {
        st.well_ink
    };
    let lift = if st.solid { s.s(3.0) } else { 0.0 };
    let box_r = Rect::from_min_max(
        pos2(r.left(), r.bottom() - h - lift),
        pos2(r.right(), r.bottom() - s.s(2.0).min(h * 0.2) - lift),
    );
    let tx = Text::new(&stroke.mark, Role::Micro, ink)
        .caps(true)
        .align(Align2::CENTER_CENTER);
    if text::measure(b.ctx(), &tx, s.tk()).x <= r.width() - s.s(2.0) {
        let _ = text::paint(b, box_r, &tx, s.tk());
    }
}

// ---- the lanes ------------------------------------------------------------------------

/// How far right of a note's start its stem stands: half a sixteenth, so a stem is under
/// the middle of a step (the board's); never past half a note's room on the screen.
pub fn stem_dx(px_per_beat: f32, s: &Style) -> f32 {
    (px_per_beat / 8.0 - s.s(1.0)).clamp(0.0, s.s(14.0))
}

/// Whether the velocity lane shows a note: the chosen row's, the selected ones, every note
/// when no row is chosen.
pub(in crate::views::piano_roll) fn in_lane(
    geo: &Geo<'_>,
    chosen: Option<usize>,
    n: &Note,
    picked: bool,
) -> bool {
    match chosen {
        Some(l) => picked || geo.axis.lane_of(n.pitch) == Some(l),
        None => true,
    }
}

/// The velocity (or release) lane.
#[allow(clippy::too_many_arguments)]
pub(in crate::views::piano_roll) fn velocity(
    b: &mut Brush,
    geo: &Geo<'_>,
    lane: Rect,
    clip: &Clip,
    calm: &Calm,
    sel: &SelSet,
    selected: &[NoteId],
    release: bool,
    s: &Style,
) {
    let t = &s.t;
    let lane = b.snap_rect(lane);
    b.register(lane, "velocity_lane", &[Tok::RowWhite], &[]);
    b.rect(lane, Fill::Solid(t.row_white));
    let (top, bottom) = (stems_top(lane, s), lane.bottom() - 3.0 * s.k);
    let level = |v: u8| bottom - (bottom - top) * f32::from(v) / 127.0;
    let end = beats_to_ticks(geo.beats(lane.right()));
    let from = beats_to_ticks(geo.beats(lane.left())) - Ticks::beats(64);
    let first = clip.notes.partition_point(|n| n.start < from);
    let caps = geo.px_per_beat >= 12.0;
    let lanes: [Option<usize>; 128] = std::array::from_fn(|k| geo.axis.lane_of(k as u8));
    let (mut last_px, mut last_y) = (i32::MIN, f32::MAX);
    for n in &clip.notes[first..] {
        if n.start > end {
            break;
        }
        let picked = sel.contains(selected, n.id);
        let row = lanes[usize::from(n.pitch.min(127))];
        if calm.chosen.is_some() && !picked && row != calm.chosen {
            continue; // `in_lane`
        }
        let x = b.snap(geo.x(ticks_to_beats(n.start)) + geo.stem);
        if x < lane.left() - 6.0 || x > lane.right() {
            continue;
        }
        let value = if release { n.release } else { n.velocity };
        let f = row.map_or(Function::Output, |l| geo.axis.family(l));
        let (stem, cap) = if n.muted || geo.is_silent(n.pitch) {
            (t.disabled, t.disabled)
        } else {
            calm.set.lane(calm.colours, f)
        };
        if release && value == 0 {
            b.circle_stroke(pos2(x + s.k, bottom), 2.5 * s.k, b.px(), cap);
            continue;
        }
        let y = b.snap(level(value));
        // Zoomed out, many notes start in one pixel column: the tallest stem is the one seen.
        let col = (x * b.ppp()).round() as i32;
        if !caps && col == last_px && y >= last_y && !picked {
            continue;
        }
        last_y = if col == last_px { last_y.min(y) } else { y };
        last_px = col;
        let w = b
            .snap(if picked { 3.0 * s.k } else { 2.0 * s.k })
            .max(b.px());
        b.rect(
            Rect::from_min_max(pos2(x, y), pos2(x + w, bottom)),
            Fill::Solid(stem),
        );
        if caps {
            let c =
                Rect::from_min_size(pos2(x + w * 0.5 - 4.0 * s.k, y), vec2(8.0 * s.k, 3.0 * s.k));
            let ink = if picked { t.text } else { cap };
            b.rrect(b.snap_rect(c), s.k, Fill::Solid(ink));
        }
    }
}

/// The seam over a lane past the first.
pub fn seam(b: &mut Brush, body: Rect, s: &Style) {
    let mut r = b.snap_rect(body);
    r.max.y = r.min.y + s.s(super::SPLIT_H).min(r.height());
    b.rect(r, Fill::Solid(Room::of(s).divider));
}

/// The colour a controller lane's curve takes: the hi-hat's own for its openness, the
/// chosen row's for any other, the track's while none is chosen.
pub(in crate::views::piano_roll) fn curve_ink(
    geo: &Geo<'_>,
    calm: &Calm,
    hat: bool,
    track: Color32,
) -> Color32 {
    let set: &NoteSet = &calm.set;
    let of = |f| set.lane(calm.colours, f).1;
    if hat {
        return of(Function::Tone);
    }
    calm.chosen.map_or(track, |l| of(geo.axis.family(l)))
}

/// Where the velocity lane's tallest stem reaches: under its caption, where the lane is
/// tall enough to have one.
pub(in crate::views::piano_roll) fn stems_top(lane: Rect, s: &Style) -> f32 {
    let captioned = lane.height() >= s.s(CAPTION_FROM);
    lane.top() + if captioned { s.s(18.0) } else { 8.0 * s.k }
}

/// The lowest lane that has room for its caption.
const CAPTION_FROM: f32 = 40.0;

/// A lane's caption at its body's top left, without a ground of its own.
pub fn caption(b: &mut Brush, words: &str, body: Rect, s: &Style) {
    let line = Rect::from_min_size(
        pos2(body.left() + s.s(8.0), body.top() + s.s(2.0)),
        vec2((body.width() - s.s(16.0)).max(1.0), s.s(14.0)),
    );
    if body.height() < s.s(CAPTION_FROM) {
        return;
    }
    let ink = crate::kit::color::ensure_contrast(s.t.text_dim, s.t.row_white, 4.5);
    let tx = Text::new(words, Role::Micro, ink)
        .align(Align2::LEFT_CENTER)
        .policy(Policy::Elide(Elide::End));
    let _ = text::paint(b, line, &tx, s.tk());
}

/// The cells beside the lanes: which row they edit, the hi-hat's scale, and round 47's keys
/// (the lanes' +, ×, pencil, line and curve). `row` the chosen row's name.
pub(in crate::views::piano_roll) fn cells(
    b: &mut Brush,
    v: &lanes::LanesView,
    rows: &[lanes::RowRects],
    row: Option<&str>,
    s: &Style,
) {
    let t = &s.t;
    let room = Room::of(s);
    for rr in rows {
        b.register(rr.cell, "lane_target", &[Tok::Panel, Tok::Text], &[]);
        b.rect(b.snap_rect(rr.cell), Fill::Solid(t.panel));
        let parts = lanes::cell_parts(rr.cell, rr.row, true, s);
        if rr.row == lanes::LaneRow::Velocity {
            let all = crate::i18n::t("drum_look.all_rows");
            let tx = Text::new(row.unwrap_or(&all), Role::Control, t.text)
                .caps(false)
                .align(Align2::LEFT_CENTER)
                .policy(Policy::Elide(Elide::Middle));
            if rr.cell.height() >= s.s(20.0) {
                let _ = text::paint(b, parts.name, &tx, s.tk());
            }
            let hint = parts.name.translate(vec2(0.0, s.s(18.0)));
            if hint.bottom() <= rr.cell.bottom() {
                let key = if row.is_some() {
                    "drum_look.row_hint"
                } else {
                    "drum_look.all_hint"
                };
                let tx = Text::key(key, Role::Label, room.soft)
                    .caps(false)
                    .align(Align2::LEFT_CENTER)
                    .policy(Policy::Elide(Elide::End));
                let _ = text::paint(b, hint, &tx, s.tk());
            }
        }
        // r48:motor — a step's row has its name here, clear of its stems.
        if matches!(rr.row, lanes::LaneRow::Step(_)) && rr.cell.height() >= s.s(26.0) {
            let words = lanes::row_name(rr.row, false);
            let tx = Text::new(&words, Role::Control, t.text)
                .caps(false)
                .align(Align2::LEFT_CENTER)
                .policy(Policy::Elide(Elide::End));
            let _ = text::paint(b, parts.name, &tx, s.tk());
        }
        lanes::cell_keys(b, v, rr.row, &parts, s);
        if let lanes::LaneRow::Ctl(k) = rr.row {
            if lanes::is_hat(k) {
                scale(b, rr.cell, s);
            }
        }
    }
}

/// The hi-hat's openness, read at the left of its lane: open at the top, half, closed.
fn scale(b: &mut Brush, cell: Rect, s: &Style) {
    if cell.height() < s.s(30.0) {
        return;
    }
    let (top, bottom) = (cell.top() + 5.0 * s.k, cell.bottom() - 4.0 * s.k);
    let line = s.s(12.0);
    let lo = cell.top() + s.s(super::SPLIT_H) + line * 0.5;
    let hi = cell.bottom() - line * 0.5 - s.s(2.0);
    let mut marks = vec![("drummer.hat.open", top), ("drummer.hat.closed", bottom)];
    if cell.height() >= s.s(56.0) {
        marks.push(("drummer.hat.half", (top + bottom) * 0.5));
    }
    let ink = crate::kit::color::ensure_contrast(s.t.text_dim, s.t.panel, 4.5);
    for (key, y) in marks {
        let y = y.clamp(lo.min(hi), hi.max(lo));
        let r = Rect::from_min_max(
            pos2(cell.left() + s.s(112.0), y - line * 0.5),
            pos2(cell.right() - s.s(8.0), y + line * 0.5),
        );
        let tx = Text::key(key, Role::Micro, ink).align(Align2::RIGHT_CENTER);
        let _ = text::paint(b, r, &tx, s.tk());
    }
}

/// A picture of the grid for Settings ▸ Appearance: three rows of eight steps — the hi-hat
/// (the chosen row) loud and soft by turns, the snare with a note and a ghost, the kick.
pub fn picture(b: &mut Brush, r: Rect, set: &NoteSet, c: NoteColours, s: &Style) {
    let t = &s.t;
    let room = Room::of(s);
    b.rect(r, Fill::Solid(t.row_white));
    let half = Rect::from_min_max(pos2(r.center().x, r.top()), r.max);
    b.rect(half, Fill::Solid(t.row_black));
    let rh = r.height() / 3.0;
    let step = r.width() / 8.0;
    let hat = Rect::from_min_size(r.min, vec2(r.width(), rh));
    b.rect(hat, Fill::Solid(room.tint));
    for i in 1..8 {
        let x = b.snap_mid(r.left() + step * i as f32);
        let c = if i == 4 { t.grid_strong } else { t.grid };
        b.vline(x, r.top(), r.bottom(), b.px(), c);
    }
    for i in 1..3 {
        let y = b.snap_mid(r.top() + rh * i as f32);
        b.hline(r.left(), r.right(), y, b.px(), t.grid);
    }
    let cell = |row: usize, at: usize| {
        Rect::from_min_size(
            pos2(r.left() + step * at as f32, r.top() + rh * row as f32),
            vec2(step, rh),
        )
        .shrink2(vec2(s.s(1.5), s.s(2.0)))
    };
    const HAT: [u8; 8] = [112, 70, 104, 72, 110, 66, 100, 96];
    for (i, v) in HAT.into_iter().enumerate() {
        let st = set.note(c, Function::Tone, v, true);
        body(b, cell(0, i), &st, v, s);
    }
    let st = set.note(c, Function::Space, 112, false);
    body(b, cell(1, 2), &st, 112, s);
    ghost(b, cell(1, 6), set.ghost(c, Function::Space, false), s);
    for (i, v) in [(0, 120u8), (3, 100), (5, 110)] {
        let st = set.note(c, Function::Source, v, false);
        body(b, cell(2, i), &st, v, s);
    }
}
