//! r45:roll-views — the tab lane's painter (ADR 0172): the strings, the bars, each note's
//! fret number with a faint bar for its length, and the techniques as tablature writes them
//! (Guitar Pro 8's play effects, the tablature books): `P.M.` and its dashes, `x`, `<12>`,
//! `/` and `\`, an arc with H or P, a bend's arrow and its amount, a wave for vibrato.
//! Theme tokens only, drawn by the kit's brush (ADR 0024).

use super::{cell_box, Cell, Geo, Label};
use crate::kit::text::{self, Role, Text};
use crate::kit::{Brush, Fill, Style};
use cantus_core::play_profile::{tech, Group};
use cantus_core::tab::Tuning;
use cantus_core::{NoteId, Ticks};
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect};

/// The words a bend's amount is written with (Guitar Pro: ¼ to 3 tones; cents, 200 a whole
/// tone, written "full").
pub fn bend_words(cents: i16) -> String {
    let c = if cents == 0 { 200 } else { cents.abs() };
    let quarters = ((c as f32) / 50.0).round() as i32;
    let (whole, rest) = (quarters / 4, quarters % 4);
    let frac = match rest {
        1 => "¼",
        2 => "½",
        3 => "¾",
        _ => "",
    };
    match (whole, frac) {
        (0, f) => f.to_string(),
        (1, "") => "full".to_string(),
        (w, f) => format!("{w}{f}"),
    }
}

/// The text a cell's number shows.
pub fn label_text(l: Label) -> String {
    match l {
        Label::Fret(f) => f.to_string(),
        Label::Dead => "x".to_string(),
        Label::Harmonic(f) => format!("<{f}>"),
        Label::Off => "?".to_string(),
    }
}

#[allow(clippy::too_many_arguments)]
pub fn lane(
    b: &mut Brush,
    g: &Geo,
    tuning: &Tuning,
    cells: &[Cell],
    selected: &dyn Fn(NoteId) -> bool,
    cursor: Option<(Ticks, u8)>,
    focused: bool,
    bars: (Ticks, Ticks),
    s: &Style,
) {
    let t = &s.t;
    let full = Rect::from_min_max(g.gutter.min, g.body.max);
    b.rect(full, Fill::Solid(t.well));
    b.rect(g.gutter, Fill::Solid(t.panel));
    b.vline(
        g.gutter.right(),
        full.top(),
        full.bottom(),
        b.px(),
        t.grid_strong,
    );
    let first = g.y(1);
    let last = g.y(tuning.strings());
    // The bars and beats over the strings' span, the roll's ladder.
    let (bar, beat) = bars;
    if beat.0 > 0 && bar.0 > 0 {
        let mut step = beat;
        while super::super::ticks_to_beats(step) * g.px_per_beat < 8.0 {
            step = step * 2;
        }
        let from = g.ticks(g.body.left()).max(Ticks::ZERO).snap_floor(step);
        let to = g.ticks(g.body.right());
        let mut k = from;
        while k <= to {
            let x = g.x(k);
            if k.0 % bar.0 == 0 {
                b.vline(x, first, last, b.px() * 1.5, t.grid_bar);
            } else {
                b.vline(
                    x,
                    first,
                    last,
                    b.px(),
                    crate::kit::color::with_alpha(t.grid, 0.6),
                );
            }
            k += step;
        }
    }
    // The strings, and their names in the gutter beside "TAB".
    for st in 1..=tuning.strings() {
        let y = g.y(st);
        b.hline(g.body.left(), g.body.right(), y, b.px(), t.text_dim);
        let r = Rect::from_min_max(
            pos2(g.gutter.right() - s.s(30.0), y - g.line * 0.5),
            pos2(g.gutter.right() - s.s(6.0), y + g.line * 0.5),
        );
        let _ = text::paint(
            b,
            r,
            &Text::new(
                // r45:integration — the open string's name in the owner's Note names setting
                tuning
                    .open
                    .get(usize::from(st).saturating_sub(1))
                    .map(|k| crate::note_names::class_flat(i32::from(*k)))
                    .unwrap_or(""),
                Role::Label,
                t.text_dim,
            )
            .align(Align2::RIGHT_CENTER),
            s.tk(),
        );
    }
    let clef = Rect::from_min_max(
        pos2(g.gutter.left() + s.s(6.0), first),
        pos2(g.gutter.left() + s.s(22.0), last),
    );
    for (i, letter) in ["T", "A", "B"].iter().enumerate() {
        let h = clef.height() / 3.0;
        let r = Rect::from_min_size(
            pos2(clef.left(), clef.top() + h * i as f32),
            vec2(clef.width(), h),
        );
        let _ = text::paint(b, r, &Text::new(letter, Role::Section, t.text), s.tk());
    }
    // The cursor, on its string.
    if let Some((at, st)) = cursor {
        let x = g.x(at);
        let r = Rect::from_center_size(pos2(x + s.s(5.0), g.y(st)), vec2(s.s(12.0), g.line));
        let a = if focused { 0.35 } else { 0.18 };
        b.rrect(
            r,
            s.s(2.0),
            Fill::Solid(crate::kit::color::with_alpha(t.selection, a)),
        );
        b.rrect_stroke(r, s.s(2.0), b.px(), t.selection);
    }
    // Each note: its length, then its number over a knockout of the well — or, crowded
    // against the number before it on its string, a dot (fix-ui, review B-L6).
    let shown = super::numbered(g, cells, selected, s);
    for (c, shown) in cells.iter().zip(shown) {
        let sel = selected(c.id);
        let ink = if sel { t.selection } else { t.text };
        let bx = cell_box(g, c, s);
        let y = g.y(c.string);
        let x_end = g.x(c.end);
        if x_end > bx.right() + s.s(2.0) {
            let len = Rect::from_min_max(
                pos2(bx.right(), y - s.s(1.5)),
                pos2(x_end - s.s(1.0), y + s.s(1.5)),
            );
            b.rrect(
                len,
                s.s(1.5),
                Fill::Solid(crate::kit::color::with_alpha(ink, 0.28)),
            );
        }
        if !shown {
            b.dot(pos2(g.x(c.start) + s.s(2.0), y), s.s(2.2), ink);
            continue;
        }
        b.rrect(bx, s.s(2.0), Fill::Solid(t.well));
        if sel {
            b.rrect(
                bx,
                s.s(2.0),
                Fill::Solid(crate::kit::color::with_alpha(t.selection, 0.18)),
            );
        }
        let colour = match c.label {
            Label::Dead => ink, // the tab's x, read as a number is (4.5:1)
            Label::Off => t.text_dim,
            _ => ink,
        };
        let _ = text::paint(
            b,
            bx,
            &Text::new(&label_text(c.label), Role::Value, colour),
            s.tk(),
        );
    }
    marks(b, g, cells, s);
}

/// The techniques' marks: those over the tab (P.M., T, vibrato, A.H., the bends) and those
/// between two notes of one string (H, P, slides).
fn marks(b: &mut Brush, g: &Geo, cells: &[Cell], s: &Style) {
    let t = &s.t;
    let top_y = g.y(1) - g.line * 1.05;
    let mark_ink = crate::kit::color::mix(t.text, t.text_dim, 0.35);
    let w = (b.px() * 1.2).max(s.s(1.1));
    // Palm mute: "P.M." at a run's first note, dashes to its last note's end.
    let mut run: Option<(f32, f32)> = None;
    let flush = |b: &mut Brush, run: &mut Option<(f32, f32)>| {
        if let Some((x0, x1)) = run.take() {
            let r = Rect::from_min_max(
                pos2(x0, top_y - g.line * 0.45),
                pos2(x0 + s.s(30.0), top_y + g.line * 0.45),
            );
            let p = text::paint(
                b,
                r,
                &Text::new("P.M.", Role::Micro, mark_ink)
                    .caps(false)
                    .align(Align2::LEFT_CENTER),
                s.tk(),
            );
            let from = p.map_or(x0 + s.s(26.0), |p| p.rect.right() + s.s(3.0));
            if x1 > from + s.s(4.0) {
                b.dashed(
                    &[pos2(from, top_y), pos2(x1, top_y)],
                    w,
                    mark_ink,
                    s.s(3.0),
                    s.s(2.5),
                );
                b.vline(x1, top_y - s.s(3.0), top_y + s.s(3.0), w, mark_ink);
            }
        }
    };
    for c in cells {
        let pm = c.tech.as_ref().is_some_and(|n| n.has(tech::PALM_MUTE));
        let x0 = g.x(c.start);
        let x1 = g.x(c.end);
        match (&mut run, pm) {
            (Some((_, end)), true) if x0 <= *end + g.px_per_beat * 1.01 => *end = end.max(x1),
            (_, true) => {
                flush(b, &mut run);
                run = Some((x0, x1));
            }
            (Some((_, end)), false) if x0 >= *end - 0.5 => flush(b, &mut run),
            _ => {}
        }
    }
    flush(b, &mut run);
    for c in cells {
        let Some(n) = c.tech else { continue };
        let bx = cell_box(g, c, s);
        let y = g.y(c.string);
        let x = bx.center().x;
        let over = |b: &mut Brush, word: &str| {
            let r = Rect::from_center_size(pos2(x, top_y - g.line * 0.9), vec2(s.s(40.0), g.line));
            let _ = text::paint(
                b,
                r,
                &Text::new(word, Role::Micro, mark_ink).caps(false),
                s.tk(),
            );
        };
        if n.has(tech::TAP) {
            over(b, "T");
        }
        if n.has(tech::HARMONIC_ARTIFICIAL) {
            over(b, "A.H.");
        }
        if let Some(p) = n.get(Group::Pitch) {
            if p.id == tech::VIBRATO {
                let (x0, x1) = (bx.left(), g.x(c.end).max(bx.right() + s.s(12.0)));
                let mut pts = Vec::new();
                let mut xx = x0;
                while xx <= x1 {
                    let ph = (xx - x0) / s.s(6.0) * std::f32::consts::PI;
                    pts.push(pos2(xx, top_y - g.line * 0.9 + ph.sin() * s.s(2.0)));
                    xx += s.s(1.0);
                }
                b.polyline(&pts, w, mark_ink);
            } else if p.id == tech::BEND || p.id == tech::RELEASE_BEND {
                // From the number's right edge up to the marks' row, the amount over it.
                let up = p.id == tech::BEND;
                let a = pos2(bx.right() + s.s(1.0), y);
                let tip = pos2(bx.right() + s.s(10.0), top_y + g.line * 0.1);
                let (from, to) = if up {
                    (a, tip)
                } else {
                    (tip, pos2(a.x + s.s(12.0), y - g.line * 0.3))
                };
                let ctrl = pos2(
                    to.x.max(from.x),
                    from.y.min(to.y) + (from.y - to.y).abs() * if up { 0.6 } else { 0.0 },
                );
                let curve: Vec<Pos2> = (0..=10)
                    .map(|i| {
                        let u = i as f32 / 10.0;
                        let p0 = from.lerp(ctrl, u);
                        let p1 = ctrl.lerp(to, u);
                        p0.lerp(p1, u)
                    })
                    .collect();
                b.polyline(&curve, w, t.text);
                // The arrow's head, pointing up for a bend, down for its release.
                let d = if up { 1.0 } else { -1.0 };
                b.polygon(
                    &[
                        to + vec2(-s.s(3.0), d * s.s(4.0)),
                        to + vec2(s.s(3.0), d * s.s(4.0)),
                        to + vec2(0.0, -d * s.s(2.0)),
                    ],
                    t.text,
                );
                let r = Rect::from_center_size(
                    pos2(tip.x, top_y - g.line * 0.75),
                    vec2(s.s(36.0), g.line),
                );
                let _ = text::paint(
                    b,
                    r,
                    &Text::new(&bend_words(p.value), Role::Micro, t.text).caps(false),
                    s.tk(),
                );
            }
        }
        connect(b, g, cells, c, &n, bx, w, s);
    }
}

/// A hammer-on's or a pull-off's arc with its letter, a slide's line from the note before
/// (or into and out of the note alone).
#[allow(clippy::too_many_arguments)]
fn connect(
    b: &mut Brush,
    g: &Geo,
    cells: &[Cell],
    c: &Cell,
    n: &cantus_core::play_profile::NoteTech,
    bx: Rect,
    w: f32,
    s: &Style,
) {
    let t = &s.t;
    let Some(k) = n.get(Group::Connect) else {
        return;
    };
    let y = g.y(c.string);
    let ink: Color32 = t.text;
    let prev = super::before(cells, c).map(|p| cell_box(g, p, s));
    if k.id == tech::HAMMER_ON || k.id == tech::PULL_OFF {
        let Some(pb) = prev else { return };
        let (x0, x1) = (pb.center().x, bx.center().x);
        let h = g.line * 0.55;
        let pts: Vec<Pos2> = (0..=12)
            .map(|i| {
                let u = i as f32 / 12.0;
                pos2(
                    x0 + (x1 - x0) * u,
                    y - g.line * 0.45 - h * (std::f32::consts::PI * u).sin(),
                )
            })
            .collect();
        b.polyline(&pts, w, ink);
        let letter = if k.id == tech::HAMMER_ON { "H" } else { "P" };
        let r = Rect::from_center_size(
            pos2((x0 + x1) * 0.5, y - g.line * 0.45 - h - s.s(5.0)),
            vec2(s.s(12.0), s.s(10.0)),
        );
        let _ = text::paint(
            b,
            r,
            &Text::new(letter, Role::Micro, ink).caps(false),
            s.tk(),
        );
    } else if k.id == tech::SLIDE {
        let rise = match (prev, super::before(cells, c)) {
            (Some(_), Some(p)) => c.pitch >= p.pitch,
            _ => k.value <= 0,
        };
        let (x0, x1) = match prev {
            Some(pb) => (pb.right() + s.s(2.0), bx.left() - s.s(2.0)),
            None => (bx.left() - s.s(12.0), bx.left() - s.s(2.0)),
        };
        let d = g.line * 0.32;
        let (a, z) = if rise {
            (pos2(x0, y + d), pos2(x1, y - d))
        } else {
            (pos2(x0, y - d), pos2(x1, y + d))
        };
        b.segment(a, z, w, ink, true);
    } else if k.id == tech::SLIDE_IN || k.id == tech::SLIDE_OUT {
        let from_below = k.value <= 0;
        let d = g.line * 0.32;
        let (x0, x1) = if k.id == tech::SLIDE_IN {
            (bx.left() - s.s(12.0), bx.left() - s.s(2.0))
        } else {
            (bx.right() + s.s(2.0), bx.right() + s.s(12.0))
        };
        let up = if k.id == tech::SLIDE_IN {
            from_below
        } else {
            k.value > 0
        };
        let (a, z) = if up {
            (pos2(x0, y + d), pos2(x1, y - d))
        } else {
            (pos2(x0, y - d), pos2(x1, y + d))
        };
        b.segment(a, z, w, ink, true);
    }
}
