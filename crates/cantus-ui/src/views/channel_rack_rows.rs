//! The calm rows' parts (round 48, ADR 0187): what a row shows beside its key — a kit's
//! hits, a channel's notes, its sound, its steps — and the channel column itself.

use super::*;
use crate::views::clips_chrome::Digits;

/// A kit's hits in one lane: a tick a hit on its step, as tall as the hit is loud, on a
/// line in the kit's colour.
#[allow(clippy::too_many_arguments)]
pub(in crate::views::channel_rack) fn hits(
    b: &mut Brush,
    sc: &Scene<'_>,
    ri: usize,
    k: &Track,
    grid: Rect,
    at: &mut Vec<Ticks>,
    s: &Style,
) {
    let row = sc.geo.rows[ri];
    let count = sc.pattern.count;
    let base = b.snap(row.top + row.height - s.s(6.0));
    let x0 = sc.cap(ri, 0).left().max(grid.left());
    let x1 = sc.cap(ri, count - 1).right().min(grid.right());
    if x1 > x0 {
        b.hline(x0, x1, base + 0.5 * b.px(), b.px(), k.rack_base);
    }
    let Some(track) = sc.app.project().tracks.get(row.track) else {
        return;
    };
    let Some(clip) = sc.pattern.clip_on(track) else {
        return;
    };
    let tall = row.height / ROW_H;
    let w = s.s(3.0).min(sc.caps.cap(Rect::ZERO, 0).width());
    let silent = super::super::silent_keys(sc.app, track, sc.axes.get(row.track)); // r48:kits
    for n in &clip.notes {
        let quiet = silent >> (n.pitch & 127) & 1 == 1;
        let muted = n.muted || clip.muted || track.muted || quiet;
        let ink = if muted { sc.d.note_muted } else { k.note_row };
        let h = s.s(5.0 + 17.0 * n.velocity as f32 / 127.0) * tall;
        clip.timeline_positions(n.start, at);
        for on in at.iter().copied() {
            let Some(step) = sc.pattern.index_of(on) else {
                continue;
            };
            let x = sc.cap(ri, step).center().x;
            if x + w < grid.left() || x - w > grid.right() {
                continue;
            }
            let r = Rect::from_min_max(pos2(x - w * 0.5, base - h), pos2(x + w * 0.5, base));
            b.rrect(b.snap_rect(r), w * 0.5, Fill::Solid(ink));
        }
    }
}

/// A melodic channel's notes as a small roll — their pitches spread over the row, in the
/// colour its clips' notes have in the arrangement, over its tinted beats — or an audio
/// channel's sound.
#[allow(clippy::too_many_arguments)]
pub(in crate::views::channel_rack) fn preview(
    b: &mut Brush,
    sc: &Scene<'_>,
    ri: usize,
    k: &Track,
    (first, last): (usize, usize),
    grid: Rect,
    at: &mut Vec<Ticks>,
    s: &Style,
) {
    let row = sc.geo.rows[ri];
    let Some(track) = sc.app.project().tracks.get(row.track) else {
        return;
    };
    // The tinted beats (a silent channel's row is plain).
    if !track.muted {
        let mut step = first;
        while step < last {
            let end = (step + sc.beats.per_beat() - sc.beats.place(step)).min(last);
            if sc.beats.even(step) {
                let e = 0.5 * sc.caps.gap;
                let (a, z) = (sc.cap(ri, step), sc.cap(ri, end - 1));
                let r = Rect::from_min_max(
                    pos2(a.left() - e, a.top()),
                    pos2(z.right() + e, z.bottom()),
                );
                b.rrect(b.snap_rect(r), s.r(2.0), Fill::Solid(k.band));
            }
            step = end;
        }
    }
    let muted = |m: bool| if m { sc.d.note_muted } else { k.note_row };
    if let Some(clip) = super::super::audio_on(sc.pattern, track) {
        let page = Rect::from_min_max(
            sc.cap(ri, first).min,
            sc.cap(ri, last.saturating_sub(1).max(first)).max,
        );
        let ink = muted(clip.muted || track.muted);
        super::super::paint::sound(b, sc.app, page, (ri, first), sc.geo, clip, sc.pattern, ink);
        return;
    }
    let Some(clip) = sc.pattern.clip_on(track) else {
        return;
    };
    let mask = clip
        .notes
        .iter()
        .fold(0u128, |m, n| m | 1u128 << (n.pitch & 127));
    let used = mask.count_ones().max(1) as f32;
    // The pattern's own pitches, from the row's top to its foot less eight points.
    let room = (row.height - s.s(8.0) - s.s(3.0)).max(1.0);
    let pitch = (room / (used - 1.0).max(1.0)).min(s.s(5.0));
    let h = s.s(3.0).min((pitch - 0.5).max(1.5));
    let top = row.top + row.height * 0.5 - pitch * (used - 1.0) * 0.5;
    for n in &clip.notes {
        // Its place among the pattern's pitches, the highest first.
        let above = mask.checked_shr(u32::from(n.pitch & 127) + 1).unwrap_or(0);
        let rank = above.count_ones() as f32;
        let y = top + rank * pitch;
        let ink = muted(n.muted || clip.muted || track.muted);
        clip.timeline_positions(n.start, at);
        for on in at.iter().copied() {
            let from = (on - sc.pattern.start).0 as f32 / sc.pattern.step.0 as f32;
            if from < 0.0 || from >= sc.pattern.count as f32 {
                continue;
            }
            let to =
                (from + n.length.0 as f32 / sc.pattern.step.0 as f32).min(sc.pattern.count as f32);
            let x0 = sc.x(ri, from, false);
            let x1 = sc.x(ri, to, true).max(x0 + 2.0);
            if x1 < grid.left() || x0 > grid.right() {
                continue;
            }
            let r = Rect::from_min_max(pos2(x0, y - h * 0.5), pos2(x1, y + h * 0.5));
            b.rrect(b.snap_rect(r), h * 0.5, Fill::Solid(ink));
        }
    }
}

/// A row's steps: the unlit ones by beat, the lit ones filled to their velocity.
pub(in crate::views::channel_rack) fn steps(
    b: &mut Brush,
    sc: &Scene<'_>,
    ri: usize,
    hue: Color32,
    (first, last): (usize, usize),
    at: &mut Vec<Ticks>,
    s: &Style,
) {
    let row = sc.geo.rows[ri];
    let chosen = sc.app.project().tracks.get(row.track);
    let chosen = chosen.is_some_and(|t| super::chosen(sc.app, t, &row, sc.axes.get(row.track)));
    let inks = [false, true].map(|even| StepInk::of(sc.d, hue, sc.colour, (even, chosen), &s.t));
    let ink = |step: usize| &inks[usize::from(sc.beats.even(step))];
    if sc.caps.cells() {
        for step in first..last {
            let r = b.snap_rect(sc.cap(ri, step));
            idle(b, r, ink(step), s);
        }
    }
    let Some(track) = sc.app.project().tracks.get(row.track) else {
        return;
    };
    let Some(clip) = sc.pattern.clip_on(track) else {
        return;
    };
    let pitch = super::super::shown_pitch(sc.app, sc.axes, sc.pattern, &row);
    let silent = super::super::silent_keys(sc.app, track, sc.axes.get(row.track)); // r48:kits
    for n in &clip.notes {
        if pitch.is_some_and(|p| p != n.pitch) {
            continue;
        }
        clip.timeline_positions(n.start, at);
        for on in at.iter().copied() {
            let Some(step) = sc.pattern.index_of(on) else {
                continue;
            };
            if step < first || step >= last {
                continue;
            }
            let r = b.snap_rect(sc.cap(ri, step));
            let quiet = silent >> (n.pitch & 127) & 1 == 1;
            let muted = n.muted || clip.muted || track.muted || quiet;
            let figure = figure(n).filter(|_| sc.caps.full());
            let level = n.velocity as f32 / 127.0;
            lit(b, r, level, muted, figure, ink(step), s);
            // r48:motor — a step that may not play.
            if sc.caps.full() && n.step.is_some_and(|p| p.chance < 100) {
                notch(b, r, level, ink(step), s);
            }
        }
    }
}

/// Where the parts of a calm row go (board 6, points from the column's left): the lamp at
/// 12, the knobs at 33.5 and 55.5, the number 72 to 93, the key 100 to 248 — a pad's 16 in,
/// its tree at 108. A column narrower than the design's keeps the controls and shortens the
/// key.
pub(in crate::views::channel_rack) fn row_rects(
    strip: Rect,
    kind: RowKind,
    s: &Style,
) -> super::super::paint::RowRects {
    let k = s.k;
    let at = |x: f32| strip.left() + x * k;
    let cy = strip.center().y;
    let knob = |x: f32| {
        let side = KNOB * k;
        Rect::from_center_size(pos2(at(x), cy), vec2(side, side))
    };
    let nh = (20.0 * k).min(strip.height() - 4.0 * k);
    let number = Rect::from_min_size(pos2(at(72.0), cy - nh * 0.5), vec2(21.0 * k, nh));
    let kh = (strip.height() - 10.0 * k).max(strip.height() * 0.7);
    let left = at(if kind == RowKind::Pad { 116.0 } else { 100.0 });
    let right = at(248.0).min(strip.right() - 10.0 * k).max(left + 24.0 * k);
    let button = Rect::from_min_max(pos2(left, cy - kh * 0.5), pos2(right, cy + kh * 0.5));
    super::super::paint::RowRects {
        strip,
        led: pos2(at(12.0), cy),
        pan: knob(33.5),
        vol: knob(55.5),
        route: Some(number),
        button,
        // From the key to the steps: a click there only selects the channel (FL's selector).
        selector: Rect::from_min_max(button.right_top(), pos2(strip.right(), button.bottom())),
        tree_x: (kind == RowKind::Pad).then(|| at(108.5)),
        fold: None,
    }
}

/// The key's right end, where its lane's arrow shows under the pointer.
pub(in crate::views::channel_rack) fn lane_arrow(key: Rect, s: &Style) -> Rect {
    let w = s.s(20.0).min(key.width() * 0.4);
    Rect::from_min_max(pos2(key.right() - w, key.top()), key.max)
}

/// A kit's arrow, after its name.
pub(in crate::views::channel_rack) fn fold_rect(
    ctx: &egui::Context,
    key: Rect,
    name: &str,
    s: &Style,
) -> Rect {
    let w = text::measure(ctx, &name_text(name, s.t.text), s.tk()).x;
    let c = (key.left() + s.s(8.0) + w + s.s(11.0)).min(key.right() - s.s(62.0));
    let c = c.max(key.left() + s.s(16.0));
    Rect::from_center_size(pos2(c, key.center().y), vec2(s.s(18.0), key.height()))
}

fn name_text(name: &str, ink: Color32) -> Text<'_> {
    Text::new(name, Role::Title, ink)
        .caps(false)
        .align(Align2::LEFT_CENTER)
        .policy(Policy::Elide(Elide::Middle))
}

/// A small filled arrow, down (open) or to the right.
pub(in crate::views::channel_rack) fn arrow(
    b: &mut Brush,
    c: Pos2,
    down: bool,
    ink: Color32,
    s: &Style,
) {
    let (w, h) = (s.s(3.5), s.s(2.5));
    let pts = if down {
        [c + vec2(-w, -h), c + vec2(w, -h), c + vec2(0.0, h)]
    } else {
        [c + vec2(-h, -w), c + vec2(h, 0.0), c + vec2(-h, w)]
    };
    b.polygon(&pts, ink);
}

/// What a calm row shows beyond the parts' places.
#[derive(Copy, Clone, Debug)]
pub(in crate::views::channel_rack) struct CalmRow<'a> {
    pub name: &'a str,
    /// The mixer track's number; `None` at rest for a pad that follows its kit's.
    pub route: Option<&'a str>,
    pub route_hovered: bool,
    pub on: bool,
    pub chosen: bool,
    pub hovered: bool,
    pub key_hovered: bool,
    pub hue: Color32,
    pub pad: bool,
    /// A kit's own row: its arrow's place, whether its pads show, its "2 of 8".
    pub kit: Option<(Rect, bool, &'a str)>,
    /// A word at the key's right end (a melodic channel shown as steps).
    pub word: Option<&'a str>,
    /// The lane's arrow: whether the lane is open.
    pub lane: Option<bool>,
    /// The tree line: where it begins, whether it ends at this pad.
    pub tree: Option<(f32, bool)>,
}

/// A row's lamp: a plain disc lit (the kit's lamp has a bezel and a spark, and stands in
/// more places than sixteen rows of one); the kit's own ring when it is not.
fn lamp(b: &mut Brush, c: Pos2, on: bool, s: &Style) {
    if !on {
        crate::kit::led::paint(b, c, s.s(9.0), false, s, Tok::Led, Tok::Panel, 1.0);
        return;
    }
    let c = pos2(b.snap_mid(c.x), b.snap_mid(c.y));
    let area = Rect::from_center_size(c, vec2(s.s(9.0), s.s(9.0)));
    b.register(area, "led", &[], &[Some(Tok::Led), Some(Tok::Panel)]);
    let rim = mix(opaque(s.t.panel), s.t.dark_shade, 0.35);
    b.circle(c, s.s(4.5), Fill::Solid(mix(rim, s.t.led, 0.35)));
    b.circle(c, s.s(3.5), Fill::Solid(s.t.led));
}

/// A calm row of the channel column.
pub(in crate::views::channel_rack) fn row(
    b: &mut Brush,
    r: &super::super::paint::RowRects,
    look: &CalmRow<'_>,
    d: &Desk,
    s: &Style,
) {
    let t = &s.t;
    b.register(r.strip, "rack_row", super::super::paint::ROW_TOKENS, &[]);
    let face = ground(d, t, look.chosen, look.hovered);
    b.rect(line_under(b, r.strip), Fill::Solid(face));
    lamp(b, r.led, look.on, s);
    if let (Some(rr), Some(route)) = (r.route, look.route) {
        let q = b.snap_rect(rr);
        b.rrect(q, s.r(3.0), Fill::Solid(d.rack_number));
        if look.route_hovered {
            b.rrect_stroke(
                q.shrink(0.5 * b.px()),
                s.r(3.0),
                b.px(),
                d.mini_panel_arc_hover,
            );
        }
        let tx = Text::new(route, Role::Control, d.rack_number_ink)
            .align(Align2::CENTER_CENTER)
            .policy(Policy::Elide(Elide::End));
        let _ = text::paint(b, rr, &tx, s.tk());
    }
    // A kit's tree: down from its key, a tick into each pad's.
    if let (Some(x), Some((from, last))) = (r.tree_x, look.tree) {
        let x = b.snap_mid(x);
        let mid = b.snap_mid(r.button.center().y);
        let to = if last { mid } else { r.strip.bottom() };
        b.vline(x, from, to, b.px(), d.rack_tree);
        b.hline(x, r.button.left(), mid, b.px(), d.rack_tree);
    }
    let touch = if look.chosen {
        Touch::Selected
    } else if look.key_hovered {
        Touch::Hover
    } else {
        Touch::Rest
    };
    let face = d.key_at(look.hue, desk_tokens::track_colour(), look.pad, touch);
    let p = b.snap_rect(r.button);
    key(b, p, &face, s);
    if look.chosen {
        // The chosen one's outline, in the theme's highlight.
        b.rrect_stroke(
            p.shrink(0.5 * b.px()),
            s.r(3.0),
            s.s(1.0).max(b.px()),
            t.highlight,
        );
    }
    let mut right = p.right() - s.s(8.0);
    let ends = Rect::from_min_max(p.min, pos2(right, p.bottom()));
    // Under the pointer the key's right end is its badges'.
    let badge = if look.key_hovered && !look.pad {
        s.s(18.0)
    } else {
        0.0
    };
    if let Some(open) = look.lane.filter(|o| *o || look.key_hovered) {
        let a = lane_arrow(p, s);
        arrow(b, a.center(), open, face.ink, s);
        right = a.left() - badge;
    } else if badge > 0.0 {
        right -= badge;
    } else if let Some((_, _, words)) = look.kit {
        let tx = Text::new(words, Role::Label, face.quiet)
            .caps(false)
            .align(Align2::RIGHT_CENTER)
            .policy(Policy::Elide(Elide::End));
        right -= text::measure(b.ctx(), &tx, s.tk()).x + s.s(4.0);
        let _ = text::paint(b, ends, &tx, s.tk());
    } else if let Some(words) = look.word {
        let tx = Text::new(words, Role::Micro, face.quiet)
            .align(Align2::RIGHT_CENTER)
            .policy(Policy::Elide(Elide::End));
        right -= text::measure(b.ctx(), &tx, s.tk()).x + s.s(4.0);
        let _ = text::paint(b, ends, &tx, s.tk());
    }
    if let Some((fold, open, _)) = look.kit {
        arrow(b, fold.center(), open, face.ink, s);
        right = right.min(fold.center().x - s.s(6.0));
    }
    if look.name.is_empty() {
        return;
    }
    // A silent pad's name is quieter: its lamp is the only other sign.
    let ink = if look.pad && !look.on {
        face.quiet
    } else {
        face.ink
    };
    let at = Rect::from_min_max(pos2(p.left() + s.s(8.0), p.top()), pos2(right, p.bottom()));
    let _ = text::paint(b, at, &name_text(look.name, ink), s.tk());
}

/// The strip of bar numbers over a pattern of several bars, each over its first step.
pub(in crate::views::channel_rack) fn bars(b: &mut Brush, sc: &Scene<'_>, strip: Rect, s: &Style) {
    let t = &s.t;
    let strip = b.snap_rect(strip);
    b.register(
        strip,
        "rack_header",
        super::super::paint::HEADER_TOKENS,
        &[],
    );
    b.rect(strip, Fill::Solid(opaque(t.panel)));
    let geo = sc.geo;
    let per_bar = sc.beats.per_bar;
    let mut every = 1usize;
    while geo.step_w * ((per_bar * every) as f32) < s.s(40.0) {
        every *= 2;
    }
    let label_every = per_bar * every;
    let first = geo.scroll_steps.floor().max(0.0) as usize;
    let visible = (strip.width() / geo.step_w).ceil() as usize + 2;
    let last = (first + visible).min(sc.pattern.count);
    let mut digits = Digits::default();
    for step in (first - first % label_every)..last {
        let (bar, _, _) = sc.beats.map.bbt(sc.pattern.tick(step));
        let on = if sc.beats.several {
            sc.beats.bar(step) && (bar - 1).rem_euclid(every as i64) == 0
        } else {
            step % label_every == 0
        };
        if !on {
            continue;
        }
        let x =
            sc.geo.grid_left + (step as f32 - geo.scroll_steps) * geo.step_w + 1.5 * sc.caps.gap;
        let tx = Text::new(digits.fmt(bar), Role::Label, t.text_dim)
            .align(Align2::LEFT_CENTER)
            .policy(Policy::Elide(Elide::End));
        let r = Rect::from_min_max(
            pos2(x, strip.top()),
            pos2(x + geo.step_w * label_every as f32 - 2.0, strip.bottom()),
        );
        let _ = text::paint(b, r, &tx, s.tk());
    }
}

/// The playing step's mark at the foot of what stands over the grid (`foot`: where the
/// edge between them runs).
pub(in crate::views::channel_rack) fn tick(
    b: &mut Brush,
    sc: &Scene<'_>,
    step: usize,
    foot: f32,
    s: &Style,
) {
    let c = sc.cap(0, step);
    let r = Rect::from_min_max(pos2(c.left(), foot - s.s(2.0)), pos2(c.right(), foot));
    b.rect(b.snap_rect(r), Fill::Solid(s.t.highlight));
}

/// The channel column: every row on screen — its ground, its lane's, its parts.
#[allow(clippy::too_many_arguments)]
pub(in crate::views::channel_rack) fn column(
    b: &mut Brush,
    app: &CantusApp,
    geo: &RackGeometry,
    clip: Rect,
    axes: &[Axis],
    kits: &mut Vec<(cantus_core::TrackId, (usize, usize), String)>,
    pattern: &Pattern,
    (pointer, hovered): (Option<Pos2>, Option<usize>),
    s: &Style,
) {
    let d = desk_tokens::of(&s.t);
    b.register(clip, "rack_channels", &[Tok::Panel], &[]);
    b.rect(b.snap_rect(clip), Fill::Solid(opaque(s.t.panel)));
    let strip_of =
        |r: &RackRow| Rect::from_min_size(pos2(clip.left(), r.top), vec2(clip.width(), r.height));
    for (ri, r) in geo.rows.iter().enumerate() {
        if r.top + r.height + r.lane_h <= clip.top() || r.top >= clip.bottom() {
            continue;
        }
        let (Some(track), Some(axis)) = (app.project().tracks.get(r.track), axes.get(r.track))
        else {
            continue;
        };
        let strip = strip_of(r);
        if r.lane_h > 0.0 {
            let lane = Rect::from_min_size(strip.left_bottom(), vec2(clip.width(), r.lane_h));
            b.rect(line_under(b, lane), Fill::Solid(d.lane));
        }
        let rr = row_rects(strip, r.kind, s);
        let on = |x: Rect| pointer.is_some_and(|p| x.contains(p));
        let chosen = chosen(app, track, r, Some(axis));
        let hovered = hovered == Some(ri);
        let mut digits = Digits::default();
        let laned = r.lane.map(|lane| {
            let pitch = (r.kind == RowKind::Pad).then(|| axis.pitch(lane));
            super::super::lane::open(app, (track.id, pitch)).is_some()
        });
        let mut look = CalmRow {
            name: &track.name,
            route: None,
            route_hovered: rr.route.is_some_and(on),
            on: !track.muted,
            chosen,
            hovered,
            key_hovered: on(rr.button),
            hue: d.hue(crate::theme::track_color(track.color)),
            pad: r.kind == RowKind::Pad,
            kit: None,
            word: None,
            lane: laned,
            tree: None,
        };
        match r.kind {
            RowKind::Track => {
                let number = track.strip.and_then(|x| app.project().strip_number(x));
                look.route = Some(number.map_or("M", |n| digits.fmt(n as i64)));
                if r.lane.is_none() {
                    let fold = fold_rect(b.ctx(), rr.button, &track.name, s);
                    let open = !app.rack.folded.contains(&track.id);
                    look.kit = Some((fold, open, kit_words(kits, track, axis, pattern)));
                } else if super::super::root_of(app, pattern, track).is_some() {
                    look.word = Some(crate::views::clips_chrome::word("rack_look.stepped"));
                }
            }
            RowKind::Pad => {
                let lane = r.lane.unwrap_or(0);
                let kit = track.instrument.pulsus();
                let index = kit.and_then(|k| k.index_of_pitch(axis.pitch(lane)));
                let pad = index.and_then(|i| kit.and_then(|k| k.pad(i)));
                look.name = axis.name_ref(lane);
                // r48:kits — heard, whichever key silenced it.
                look.on = !super::super::pad_silent(app, track, axis.pitch(lane));
                // Its mixer track, where it is not its kit's — or its row is under the
                // pointer, which is how one is given it.
                let own = pad.and_then(|x| cantus_core::padout::pad_track(app.project(), track, x));
                // (A pad of any other kit plays where its kit does: r48:kits.)
                if pad.is_some() && (own != track.strip || hovered) {
                    let number = own.and_then(|x| app.project().strip_number(x));
                    look.route = Some(number.map_or("M", |n| digits.fmt(n as i64)));
                }
                let from = match ri.checked_sub(1).map(|i| &geo.rows[i]) {
                    Some(p) if p.kind == RowKind::Track => {
                        row_rects(strip_of(p), p.kind, s).button.bottom()
                    }
                    Some(p) => p.top + p.height,
                    None => r.top,
                };
                // Highest pad first: lane 0 is the kit's last row.
                look.tree = Some((from, lane == 0));
                let renaming = app
                    .rack
                    .rename
                    .as_ref()
                    .is_some_and(|(t, i, _)| *t == track.id && index == Some(*i));
                if renaming {
                    look.name = "";
                }
            }
        }
        row(b, &rr, &look, &d, s);
        // A hosted instrument that stopped working (round 29, ADR 0063).
        if r.kind == RowKind::Track {
            crate::views::plugin_notice::paint_rack_stopped(b, rr.button, app, track.id, s);
        }
    }
}

/// A kit's "2 of 8": how many of its pads play in the pattern. Written again only when it
/// changes.
fn kit_words<'a>(
    kits: &'a mut Vec<(cantus_core::TrackId, (usize, usize), String)>,
    track: &cantus_core::Track,
    axis: &Axis,
    pattern: &Pattern,
) -> &'a str {
    let played = pattern.clip_on(track).map_or(0u128, |c| {
        c.notes.iter().fold(0, |m, n| m | 1u128 << (n.pitch & 127))
    });
    let plays = (0..axis.len())
        .filter(|l| played >> (axis.pitch(*l) & 127) & 1 == 1)
        .count();
    let now = (plays, axis.len());
    let i = match kits.iter().position(|(t, _, _)| *t == track.id) {
        Some(i) => i,
        None => {
            kits.push((track.id, (usize::MAX, 0), String::new()));
            kits.len() - 1
        }
    };
    let kit = &mut kits[i];
    if kit.1 != now {
        kit.1 = now;
        kit.2 = crate::i18n::tf("rack_look.kit", &[("n", &now.0), ("of", &now.1)]);
    }
    &kit.2
}
