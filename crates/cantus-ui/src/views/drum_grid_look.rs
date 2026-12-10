//! Settings ▸ Appearance's rows for the drum grid (round 48, ADR 0185): its look — the calm
//! rows or round 47's grid — and how the calm one colours its notes, each choice a small
//! grid drawn by the grid's own painter in the theme showing now.

use super::appearance_preview::{tiles, Choice, Painting, PIC};
use super::piano_roll::calm::{notes, Room, CLASSIC};
use crate::app::CantusApp;
use crate::kit::color::{mix, with_alpha};
use crate::kit::light::{self, RaisedOpts};
use crate::kit::note_colours::{NoteColours, NoteSet};
use crate::kit::tokens::Function;
use crate::kit::{with_brush, Brush, Fill, Style};
use egui::{pos2, vec2, Rect, Ui};

/// The two rows.
pub fn settings(app: &mut CantusApp, ui: &mut Ui) {
    let colours = NoteColours::of(app.settings.roll.drum_note_colours);
    grid_row(app, ui, colours);
    colours_row(app, ui, colours);
}

fn grid_row(app: &mut CantusApp, ui: &mut Ui, colours: NoteColours) {
    let calm = move |p: &egui::Painter, r: Rect, s: &Style| {
        with_brush(p, |b| calm_picture(b, r, colours, s))
    };
    let classic =
        |p: &egui::Painter, r: Rect, s: &Style| with_brush(p, |b| classic_picture(b, r, s));
    let now = usize::from(app.settings.roll.drum_grid_look == CLASSIC);
    let choices = [
        Choice {
            key: "drum_look.grid.calm",
            paint: &calm,
        },
        Choice {
            key: "drum_look.grid.classic",
            paint: &classic,
        },
    ];
    let what = "drum_look.grid.what";
    if let Some(i) = tiles(ui, "drum_look.grid", what, now, &choices, PIC) {
        app.settings.roll.drum_grid_look = i as u8;
        app.store_settings();
    }
}

fn colours_row(app: &mut CantusApp, ui: &mut Ui, now: NoteColours) {
    let paints: Vec<Painting> = NoteColours::ALL
        .into_iter()
        .map(|c| {
            Box::new(move |p: &egui::Painter, r: Rect, s: &Style| {
                let set = NoteSet::current(&s.t);
                with_brush(p, |b| notes::picture(b, r, &set, c, s))
            }) as Painting
        })
        .collect();
    let choices: Vec<Choice<'_>> = NoteColours::ALL
        .iter()
        .zip(&paints)
        .map(|(c, p)| Choice {
            key: c.name_key(),
            paint: p.as_ref(),
        })
        .collect();
    let what = "drum_look.notes.what";
    let at = usize::from(now.index());
    if let Some(i) = tiles(ui, "drum_look.notes", what, at, &choices, PIC) {
        app.settings.roll.drum_note_colours = i as u8;
        app.store_settings();
    }
}

/// How wide the rows' headers are in a picture, in points.
const HEAD: f32 = 44.0;

/// A bar standing for a row's name.
fn word(b: &mut Brush, r: Rect, w: f32, c: egui::Color32, s: &Style) {
    let bar = Rect::from_center_size(
        pos2(r.left() + s.s(12.0) + s.s(w) * 0.5, r.center().y),
        vec2(s.s(w), s.s(3.0)),
    );
    b.rrect(bar, s.s(1.5), Fill::Solid(c));
}

/// The calm rows: flat headers with their families' marks, the notes beside them.
fn calm_picture(b: &mut Brush, r: Rect, colours: NoteColours, s: &Style) {
    let t = &s.t;
    let set = NoteSet::current(t);
    let room = Room::of(s);
    let rh = r.height() / 3.0;
    let head = Rect::from_min_size(r.min, vec2(s.s(HEAD), r.height()));
    b.rect(head, Fill::Solid(t.panel));
    let rows = [
        (Function::Tone, 20.0),
        (Function::Space, 14.0),
        (Function::Source, 18.0),
    ];
    for (i, (f, w)) in rows.into_iter().enumerate() {
        let row = Rect::from_min_size(
            pos2(head.left(), head.top() + rh * i as f32),
            vec2(head.width(), rh),
        );
        if i == 0 {
            b.rect(row, Fill::Solid(room.chosen(t.panel)));
        }
        let mark = Rect::from_center_size(
            pos2(row.left() + s.s(4.5), row.center().y),
            vec2(s.s(2.5), rh * 0.6),
        );
        b.rrect(mark, s.s(1.0), Fill::Solid(set.row_mark(f)));
        word(b, row, w, with_alpha(t.text, 0.75), s);
    }
    let rest = Rect::from_min_max(pos2(head.right(), r.top()), r.max);
    notes::picture(b, rest, &set, colours, s);
    b.vline(
        b.snap_mid(head.right()),
        r.top(),
        r.bottom(),
        b.px(),
        room.divider,
    );
}

/// Round 47's grid: light keys, every note a block in the track's colour.
fn classic_picture(b: &mut Brush, r: Rect, s: &Style) {
    let t = &s.t;
    let rh = r.height() / 3.0;
    let head = s.s(HEAD);
    let rest = Rect::from_min_max(pos2(r.left() + head, r.top()), r.max);
    b.rect(rest, Fill::Solid(t.panel));
    let step = rest.width() / 8.0;
    for i in 0..8 {
        let x = b.snap_mid(rest.left() + step * i as f32);
        b.vline(x, r.top(), r.bottom(), b.px(), t.grid_strong);
    }
    let block = mix(t.panel, t.hue_dynamics, 0.62);
    let ink = crate::kit::color::on_fill(t.key_white);
    let rows: [(f32, &[usize]); 3] = [
        (20.0, &[0, 1, 2, 3, 4, 5, 6, 7]),
        (14.0, &[2, 6]),
        (18.0, &[0, 3, 5]),
    ];
    for (i, (w, steps)) in rows.into_iter().enumerate() {
        let top = r.top() + rh * i as f32;
        let key = Rect::from_min_size(pos2(r.left(), top), vec2(head, rh));
        let opts = RaisedOpts {
            drop: false,
            k: s.k,
            depth: t.depth,
            ..Default::default()
        };
        let face = key.shrink2(vec2(1.0, 0.5));
        light::raised(b, face, s.r(2.0), t.key_white, opts);
        word(b, key, w, with_alpha(ink, 0.7), s);
        b.hline(
            rest.left(),
            rest.right(),
            b.snap_mid(top + rh),
            b.px(),
            t.grid,
        );
        for at in steps {
            let n = Rect::from_min_size(pos2(rest.left() + step * *at as f32, top), vec2(step, rh))
                .shrink2(vec2(s.s(1.0), s.s(1.0)));
            b.rrect(b.snap_rect(n), s.r(2.0), Fill::Solid(block));
            let attack = Rect::from_min_size(n.min, vec2(s.s(1.5), n.height()));
            b.rect(b.snap_rect(attack), Fill::Solid(mix(block, t.text, 0.35)));
        }
    }
}
