//! r46:drum-song — the grouped drum grid drawn (ADR 0179; the owner's mock-up in
//! `docs/round46/drum-song/`): a piece's key with its fold mark and its name, an unfolded
//! piece's strokes indented under it, a folded key's legend of the strokes it holds; the
//! lane of an unfolded piece's head, the line between two pieces; and how a stroke reads on
//! a folded row ([`StrokeLook`]).

use super::drum_grid_groups::{set_open, GLane, LaneKind, StrokeLook, STROKE_LOOK};
use super::piano_roll::Axis;
use crate::app::CantusApp;
use crate::kit::color::{mix, with_alpha};
use crate::kit::light::{self, RaisedOpts};
use crate::kit::text::{self, Elide, Policy, Role, Text};
use crate::kit::{Brush, Fill, Style};
use cantus_core::TrackId;
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect};

/// How far an unfolded piece's strokes stand in, and the fold mark's room, in points.
pub const INDENT: f32 = 12.0;
pub const FOLD_W: f32 = 16.0;

/// The width a grouped lane's key needs past its name, in points (at 100 %): the fold mark,
/// the indent, the legend.
pub fn extra_w(axis: &Axis, lane: usize, s: &Style, ctx: &egui::Context) -> f32 {
    let Some(g) = axis.group(lane) else {
        return 0.0;
    };
    match g.kind {
        LaneKind::Single => 0.0,
        LaneKind::Child => INDENT,
        LaneKind::Head => FOLD_W,
        LaneKind::Folded => FOLD_W + legend_w(&g.legend, s, ctx) / s.k,
    }
}

fn chip_w(m: &str, s: &Style, ctx: &egui::Context) -> f32 {
    let tx = Text::new(m, Role::Micro, s.t.text).caps(false);
    text::measure(ctx, &tx, s.tk()).x + s.s(6.0)
}

fn legend_w(legend: &[String], s: &Style, ctx: &egui::Context) -> f32 {
    if legend.is_empty() {
        return 0.0;
    }
    legend
        .iter()
        .map(|m| chip_w(m, s, ctx) + s.s(3.0))
        .sum::<f32>()
        + s.s(4.0)
}

/// A grouped lane's key: the light key (indented for a stroke), the fold mark, the name, the
/// legend. `base` the key's fill, `ink` its text.
#[allow(clippy::too_many_arguments)]
pub fn key(
    b: &mut Brush,
    r: Rect,
    g: &GLane,
    name: &str,
    base: Color32,
    ink: Color32,
    depth: f32,
    s: &Style,
) {
    let mut key = r.shrink2(vec2(1.0, 0.5));
    if g.kind == LaneKind::Child {
        // The thread that ties a piece's strokes to it.
        let x = r.left() + s.s(INDENT * 0.5);
        b.vline(
            b.snap_mid(x),
            r.top(),
            r.bottom(),
            s.s(1.0).max(b.px()),
            with_alpha(ink, 0.35),
        );
        key.min.x += s.s(INDENT);
    }
    light::raised(
        b,
        key,
        s.r(2.0),
        base,
        RaisedOpts {
            drop: false,
            k: s.k,
            depth,
            ..Default::default()
        },
    );
    let mut text_r = key.shrink2(vec2(s.s(6.0), 0.0));
    if g.folds() {
        let c = pos2(key.left() + s.s(9.0), key.center().y);
        chevron(
            b,
            c,
            s.s(3.5),
            g.kind == LaneKind::Head,
            with_alpha(ink, 0.75),
            s,
        );
        text_r.min.x = key.left() + s.s(FOLD_W + 1.0);
    }
    if g.kind == LaneKind::Folded && !g.legend.is_empty() {
        let mut x = text_r.right();
        for m in g.legend.iter().rev() {
            let w = chip_w(m, s, b.ctx());
            let h = (key.height() * 0.62).min(s.s(14.0));
            let chip = Rect::from_min_max(
                pos2(x - w, key.center().y - h / 2.0),
                pos2(x, key.center().y + h / 2.0),
            );
            b.rrect(chip, s.r(2.0), Fill::Solid(with_alpha(ink, 0.12)));
            let tx = Text::new(m, Role::Micro, ink)
                .caps(false)
                .align(Align2::CENTER_CENTER);
            let _ = text::paint(b, chip, &tx, s.tk());
            x -= w + s.s(3.0);
        }
        text_r.max.x = x - s.s(1.0);
    }
    if r.height() >= 9.0 {
        let role = if g.folds() {
            Role::Section
        } else {
            Role::Label
        };
        let tx = Text::new(name, role, ink)
            .caps(false)
            .align(Align2::LEFT_CENTER)
            .policy(Policy::Elide(Elide::Middle));
        let _ = text::paint(b, text_r, &tx, s.tk());
    }
}

/// The fold mark: ▸ folded, ▾ unfolded, a thin chevron round `c`.
pub fn chevron(b: &mut Brush, c: Pos2, h: f32, open: bool, color: Color32, s: &Style) {
    let pts = if open {
        [
            pos2(c.x - h, c.y - h * 0.5),
            pos2(c.x, c.y + h * 0.5),
            pos2(c.x + h, c.y - h * 0.5),
        ]
    } else {
        [
            pos2(c.x - h * 0.5, c.y - h),
            pos2(c.x + h * 0.5, c.y),
            pos2(c.x - h * 0.5, c.y + h),
        ]
    };
    b.polyline(&pts, s.s(1.4), color);
}

/// Under a grouped lane: an unfolded piece's head lane quieter than the rows (nothing is
/// drawn on it), and a line over a piece's top lane parting it from the piece above.
pub fn lane_under(b: &mut Brush, row: Rect, g: &GLane, head_fill: Color32, line: Color32) {
    if g.kind == LaneKind::Head {
        b.rect(row, Fill::Solid(head_fill));
    }
    if g.top {
        b.hline(
            row.left(),
            row.right(),
            row.top() + 0.5 * b.px(),
            b.px(),
            line,
        );
    }
}

/// Whether a folded lane's note at `key` is drawn with its piece's name (no: only the
/// strokes past the main one carry a mark).
pub fn plain_label(g: &GLane) -> bool {
    g.kind != LaneKind::Folded
}

/// A note of `key` on a grouped lane: on a folded lane, a stroke past the main one reads as
/// [`STROKE_LOOK`] says. `fill` the note's fill, `ink` its name's colour, `room` the
/// grid's ground (for the hollow shades).
#[allow(clippy::too_many_arguments)]
pub fn note_mark(
    b: &mut Brush,
    r: Rect,
    g: &GLane,
    key: u8,
    fill: Color32,
    ink: Color32,
    room: Color32,
    s: &Style,
) {
    if g.kind != LaneKind::Folded {
        return;
    }
    let Some(st) = g.stroke(key) else {
        return;
    };
    if st.index == 0 || r.width() < s.s(6.0) || r.height() < s.s(6.0) {
        return;
    }
    match STROKE_LOOK {
        StrokeLook::Mark => {
            let tx = Text::new(&st.mark, Role::Micro, ink)
                .caps(false)
                .align(Align2::CENTER_CENTER);
            // The mark whole or not at all; a note too narrow for it keeps its colour.
            if text::measure(b.ctx(), &tx, s.tk()).x <= r.width() - s.s(2.0) {
                let _ = text::paint(b, r, &tx, s.tk());
            }
        }
        StrokeLook::Shade => shade(b, r, st.index, fill, room, s),
        StrokeLook::Sign => sign(b, r, &st.id, ink, s),
    }
}

/// B: the strokes past the main one hollow, lighter, striped or half full.
fn shade(b: &mut Brush, r: Rect, index: usize, fill: Color32, room: Color32, s: &Style) {
    let inner = r.shrink(s.s(1.6));
    match index % 4 {
        1 => b.rrect(inner, s.r(1.0), Fill::Solid(room)),
        2 => b.rrect(inner, s.r(1.0), Fill::Solid(mix(fill, room, 0.5))),
        3 => {
            b.rrect(inner, s.r(1.0), Fill::Solid(room));
            let step = s.s(4.0);
            let mut x = inner.left() - inner.height();
            while x < inner.right() {
                let a = pos2(
                    x.max(inner.left()),
                    inner.bottom() - (x.max(inner.left()) - x),
                );
                let e = (x + inner.height()).min(inner.right());
                b.segment(a, pos2(e, inner.bottom() - (e - x)), s.s(1.2), fill, false);
                x += step;
            }
        }
        _ => {
            b.rrect(inner, s.r(1.0), Fill::Solid(room));
            b.rect(
                Rect::from_min_max(pos2(inner.left(), inner.center().y), inner.max),
                Fill::Solid(fill),
            );
        }
    }
}

/// C: drum notation's sign for the stroke, drawn on the note.
fn sign(b: &mut Brush, r: Rect, id: &str, ink: Color32, s: &Style) {
    let c = r.center();
    let h = (r.height().min(r.width()) * 0.32).max(s.s(2.0));
    let w = s.s(1.3);
    match id {
        "open" => b.circle_stroke(c, h, w, ink),
        "rimshot" => {
            b.circle_stroke(c, h, w, ink);
            b.segment(
                pos2(c.x - h * 1.2, c.y + h * 1.2),
                pos2(c.x + h * 1.2, c.y - h * 1.2),
                w,
                ink,
                true,
            );
        }
        "sidestick" => {
            b.circle_stroke(c, h * 1.15, w, ink);
            let q = h * 0.6;
            b.segment(pos2(c.x - q, c.y - q), pos2(c.x + q, c.y + q), w, ink, true);
            b.segment(pos2(c.x - q, c.y + q), pos2(c.x + q, c.y - q), w, ink, true);
        }
        "bell" => b.polyline(
            &[
                pos2(c.x, c.y - h),
                pos2(c.x + h, c.y),
                pos2(c.x, c.y + h),
                pos2(c.x - h, c.y),
                pos2(c.x, c.y - h),
            ],
            w,
            ink,
        ),
        "roll" | "buzz" | "press" => {
            let n = if id == "roll" { 3 } else { 1 };
            for i in 0..n {
                let y = c.y + (i as f32 - (n - 1) as f32 / 2.0) * h * 0.8;
                b.segment(
                    pos2(c.x - h, y + h * 0.3),
                    pos2(c.x + h, y - h * 0.3),
                    w,
                    ink,
                    true,
                );
            }
        }
        "flam" | "drag" => {
            let n = if id == "flam" { 1 } else { 2 };
            for i in 0..n {
                let x = r.left() + s.s(3.0) + i as f32 * h * 1.4;
                b.dot(pos2(x, c.y + h * 0.4), h * 0.45, ink);
                b.segment(
                    pos2(x + h * 0.4, c.y + h * 0.4),
                    pos2(x + h * 0.4, c.y - h),
                    w * 0.8,
                    ink,
                    false,
                );
            }
        }
        _ => {
            // Every other stroke: a cross (the hi-hat's foot, a choke, a stroke of the kit's own).
            let q = h * 0.8;
            b.segment(pos2(c.x - q, c.y - q), pos2(c.x + q, c.y + q), w, ink, true);
            b.segment(pos2(c.x - q, c.y + q), pos2(c.x + q, c.y - q), w, ink, true);
        }
    }
}

/// r47:drummer (ADR 0183) — how a rudiment (a flam, a drag, a ruff, a roll) reads on a note
/// of the drum grid: a setting (`RollPrefs::drum_tech_look`), the owner's pick the default.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum TechLook {
    /// A: its strokes where they sound — each grace a sliver before the note at its time
    /// (never closer than a hair apart), as tall as it is loud; a roll's strokes as ticks
    /// through the note.
    Heard,
    /// B: the score's sign — the grace notes (slashed for a flam, beamed for a drag or a
    /// ruff) just inside the note's start; a roll's three strokes across it.
    Sign,
}

/// The look a new user sees (provisional until the owner's word: the mock-up's A).
pub const TECH_LOOK_DEFAULT: u8 = 0;

impl TechLook {
    pub fn of(v: u8) -> TechLook {
        if v == 1 {
            TechLook::Sign
        } else {
            TechLook::Heard
        }
    }
}

/// `n` grace notes centred on `c`, `h` tall, as a score writes them: small heads with their
/// stems up, a beam joining two or three, a slash through a lone one (a flam's acciaccatura).
pub fn grace_sign(b: &mut Brush, c: Pos2, h: f32, n: usize, ink: Color32) {
    let n = n.clamp(1, 3);
    let w = (h * 0.1).max(b.px());
    let head = h * 0.17;
    let gap = h * 0.4;
    let span = gap * (n as f32 - 1.0);
    let y_head = c.y + h * 0.3;
    let y_top = c.y - h * 0.48;
    let x0 = c.x - span / 2.0 - head * 0.4;
    let stem = |i: usize| x0 + i as f32 * gap + head * 0.85;
    for i in 0..n {
        let x = x0 + i as f32 * gap;
        b.dot(pos2(x, y_head), head, ink);
        b.segment(
            pos2(stem(i), y_head - head * 0.3),
            pos2(stem(i), y_top),
            w,
            ink,
            false,
        );
    }
    if n == 1 {
        // The flag, and the slash through stem and flag.
        let s0 = stem(0);
        b.segment(
            pos2(s0, y_top),
            pos2(s0 + h * 0.22, y_top + h * 0.26),
            w,
            ink,
            true,
        );
        b.segment(
            pos2(s0 - h * 0.2, c.y + h * 0.08),
            pos2(s0 + h * 0.24, y_top + h * 0.02),
            w,
            ink,
            true,
        );
    } else {
        let beam = (w * 2.0).max(b.px() * 1.5);
        b.rect(
            Rect::from_min_max(
                pos2(stem(0) - w * 0.5, y_top),
                pos2(stem(n - 1) + w * 0.5, y_top + beam),
            ),
            Fill::Solid(ink),
        );
    }
}

/// A note's rudiment on the drum grid, in the look chosen: `r` the note, `fill` its fill,
/// `ink` its name's ink, `px_per_ms` the grid's scale in time, `px_per_beat` its scale in
/// beats. `false` when the note carries no rudiment (the roll's marks then draw its others).
#[allow(clippy::too_many_arguments)]
pub fn rudiment_on_note(
    b: &mut Brush,
    r: Rect,
    tq: &cantus_core::play_profile::NoteTech,
    look: TechLook,
    fill: Color32,
    ink: Color32,
    px_per_ms: f32,
    px_per_beat: f32,
    s: &Style,
) -> bool {
    use cantus_core::play_profile::tech;
    use cantus_core::rudiment;
    let Some((id, value)) = rudiment::of(Some(tq)) else {
        return false;
    };
    let roll = id == tech::ROLL;
    match look {
        TechLook::Heard if !roll => {
            let (graces, n) = rudiment::graces(id, value);
            // A hair apart at least, so a flam is seen at any zoom.
            let min_gap = s.s(3.0);
            let w = s.s(2.0).max(b.px() * 2.0);
            let mut x = r.left();
            for k in (0..n).rev() {
                let want = r.left() + graces[k].at * px_per_ms;
                x = want.min(x - min_gap);
                let h = r.height() * (0.35 + 0.65 * graces[k].level);
                let bar = Rect::from_center_size(pos2(x, r.center().y), vec2(w, h));
                b.rrect(
                    bar,
                    s.r(1.0).min(w * 0.5),
                    Fill::Solid(mix(fill, ink, 0.25)),
                );
            }
        }
        TechLook::Heard => {
            // A roll: a tick through the note at each stroke past the first.
            let rate = f32::from(rudiment::roll_rate(value));
            let step = px_per_beat / rate;
            if step >= s.s(2.5) {
                let mut x = r.left() + step;
                let w = s.s(1.0).max(b.px());
                while x < r.right() - s.s(1.0) {
                    b.vline(
                        b.snap_mid(x),
                        r.top() + r.height() * 0.22,
                        r.bottom() - r.height() * 0.22,
                        w,
                        with_alpha(ink, 0.7),
                    );
                    x += step;
                }
            } else {
                let h = (r.height() * 0.62).min(s.s(12.0));
                super::piano_roll::glyph::mark(
                    b,
                    r.center(),
                    h,
                    cantus_core::play_profile::Glyph::Slashes,
                    ink,
                );
            }
        }
        TechLook::Sign => {
            let h = (r.height() * 0.7).min(s.s(13.0));
            if roll {
                super::piano_roll::glyph::mark(
                    b,
                    r.center(),
                    h,
                    cantus_core::play_profile::Glyph::Slashes,
                    ink,
                );
            } else {
                let n = rudiment::graces_of(id);
                let wide = h * (0.55 + 0.4 * (n as f32 - 1.0));
                // Inside the note's start in its name's ink when it has the room, else just
                // before it in the note's own colour (on the grid's ground).
                let (cx, col) = if r.width() >= wide + s.s(4.0) {
                    (r.left() + s.s(2.0) + wide * 0.5, ink)
                } else {
                    (r.left() - s.s(1.0) - wide * 0.5, fill)
                };
                grace_sign(b, pos2(cx, r.center().y), h, n, col);
            }
        }
    }
    true
}

/// A click on a grouped key: a head anywhere, or a folded key's fold mark, folds or unfolds
/// its piece (one undo step); `false` when the click is the key's own (it plays the row).
pub fn key_click(
    app: &mut CantusApp,
    axis: &Axis,
    lane: usize,
    keys: Rect,
    pos: Pos2,
    s: &Style,
    track: TrackId,
) -> bool {
    let Some(g) = axis.group(lane) else {
        return false;
    };
    // r48:drum — the calm rows' mark stands past the family's.
    let mark = if app.piano_roll.calm {
        crate::views::piano_roll::calm::FOLD_X
    } else {
        FOLD_W + 2.0
    };
    let on_mark = pos.x <= keys.left() + s.s(mark);
    let open = match g.kind {
        LaneKind::Head => false,
        LaneKind::Folded if on_mark => true,
        _ => return false,
    };
    let piece = g.piece.clone();
    set_open(app, track, &piece, open);
    true
}

/// r47:drummer (ADR 0183 §7) — Settings ▸ Appearance's row for how a rudiment reads (the
/// owner's word, 2026-12-08: A by default, B a setting), with a snare's flam, drag, ruff
/// and roll drawn live in the look chosen beside it.
pub fn look_setting(app: &mut CantusApp, ui: &mut egui::Ui, label_w: f32) {
    use crate::kit::text::Src;
    ui.horizontal(|ui| {
        crate::views::workspace_widgets::row_label(ui, "drummer.look", label_w, 24.0);
        let mut sel = usize::from(app.settings.roll.drum_tech_look == 1);
        let labels = [
            Src::Key("drummer.look.heard"),
            Src::Key("drummer.look.sign"),
        ];
        let name = crate::i18n::t("drummer.look");
        // r47:inserts — the choice and its preview side by side where the page holds them,
        // the preview under the choice where it does not (and in a sideways scroll where not
        // even the preview fits): at 150 % on a 1 366-px screen it ran past the page, cut.
        let st = Style::current();
        let seg_w = st
            .s(300.0)
            .max(crate::kit::segmented::label_need(ui.ctx(), &labels, &st) * labels.len() as f32);
        let side =
            seg_w + st.s(10.0) + st.s(PREVIEW_W) <= crate::views::appearance_preview::room(ui);
        // The choice, and the look in force after it.
        let mut choose = |ui: &mut egui::Ui| {
            let r = crate::views::appearance_preview::segmented_fit(
                ui, &mut sel, &labels, &name, 300.0,
            );
            if r.changed() {
                app.settings.roll.drum_tech_look = sel as u8;
                app.store_settings();
            }
            TechLook::of(app.settings.roll.drum_tech_look)
        };
        if side {
            let look = choose(ui);
            ui.add_space(st.s(10.0));
            look_preview(ui, look);
        } else {
            ui.vertical(|ui| {
                let look = choose(ui);
                let room = crate::views::appearance_preview::room(ui);
                if st.s(PREVIEW_W) <= room {
                    look_preview(ui, look);
                } else {
                    egui::ScrollArea::horizontal()
                        .id_salt("drummer-look-preview")
                        .max_width(room)
                        .auto_shrink([false, true])
                        .show(ui, |ui| look_preview(ui, look));
                }
            });
        }
    });
    ui.horizontal(|ui| {
        crate::views::workspace_widgets::row_label(ui, "", label_w, 18.0);
        ui.vertical(|ui| {
            crate::views::workspace_settings::note(ui, &crate::i18n::t("drummer.look.hint"), false)
        });
    });
}

/// The rudiments' preview's width (points at 100 %).
const PREVIEW_W: f32 = 280.0;

/// A snare's row with a flam, a drag, a ruff and a roll on it, in `look`.
fn look_preview(ui: &mut egui::Ui, look: TechLook) {
    use cantus_core::play_profile::{tech, NoteTech, Tech};
    let s = Style::current();
    let (rect, _) = ui.allocate_exact_size(vec2(s.s(PREVIEW_W), s.s(30.0)), egui::Sense::hover());
    let beat = s.s(64.0);
    // At 120 BPM: a millisecond is a beat's 1/500th.
    let px_per_ms = beat / 500.0;
    crate::kit::with_brush(ui.painter(), |b| {
        b.register(rect, "drummer_look_preview", &[crate::kit::Tok::Panel], &[]);
        b.rrect(rect, s.r(3.0), Fill::Solid(s.t.well));
        let x0 = rect.left() + s.s(12.0);
        for k in 0..=4 {
            let x = x0 + k as f32 * beat;
            if x < rect.right() - s.s(2.0) {
                b.vline(b.snap_mid(x), rect.top(), rect.bottom(), b.px(), s.t.grid);
            }
        }
        let fill = s.t.highlight;
        let ink = s.t.highlight_glyph;
        let notes = [
            (0.3f32, 0.5f32, tech::FLAM),
            (1.3, 0.5, tech::DRAG),
            (2.3, 0.5, tech::RUFF),
            (3.2, 0.7, tech::ROLL),
        ];
        for (at, len, id) in notes {
            let r = Rect::from_min_size(
                pos2(x0 + at * beat, rect.top() + s.s(6.0)),
                vec2(len * beat, rect.height() - s.s(12.0)),
            );
            b.rrect(r, s.r(2.0), Fill::Solid(fill));
            let tq = NoteTech::EMPTY.with(Tech::with(id, 0));
            let _ = rudiment_on_note(b, r, &tq, look, fill, ink, px_per_ms, beat, &s);
        }
    });
}
