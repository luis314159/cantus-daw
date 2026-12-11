//! The channel rack's calm rows (round 48, ADR 0187; the owner's board 6 v2,
//! `docs/round48/design/desk/6v2-rack-*.png`): a row's lamp, two plain knobs, its number and
//! its raised key in one set of columns for channels and pads; its music beside them — a
//! kit's hits, a melodic channel's notes, an audio channel's sound, or quiet steps.
//!
//! Everything here reads and draws; the layout, the hit tests and the commands are the
//! rack's own, the same for the old rows (`channel_rack_paint.rs`). Every colour is the
//! theme's or the desk's ([`crate::kit::desk_tokens`]).

use super::look::StepColour;
use super::{Pattern, RackGeometry, RackRow, RowKind, ANY_PITCH};
use crate::app::CantusApp;
use crate::kit::color::{mix, opaque, with_alpha};
use crate::kit::desk_tokens::{self, Desk, KeyFace, Touch, Track};
use crate::kit::text::{self, Elide, Policy, Role, Text};
use crate::kit::{Brush, Fill, Style, Tok, Tokens};
use crate::views::piano_roll::Axis;
use cantus_core::play_profile::tech;
use cantus_core::Ticks;
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect};

#[path = "channel_rack_rows.rs"]
mod rows;
pub(super) use rows::*;

/// A row's height at 100 %, and the old rows'.
pub(super) const ROW_H: f32 = 34.0;
pub(super) const ROW_H_CLASSIC: f32 = 30.0;
/// The channel column's width; the steps begin in it (board 6).
pub(super) const CHANNELS_W: f32 = 258.0;
/// What a mini knob takes: its 20 points and three round it.
pub(super) const KNOB: f32 = 26.0;
/// The least a step takes while whole bars are fitted to the window, past the first two;
/// and the most (a cap much wider than it is tall stops reading as a step).
pub(super) const FIT_STEP_W: f32 = 26.5;
pub(super) const MOST_STEP_W: f32 = 44.0;
/// The strip of bar numbers, under the head of a pattern of several bars.
pub(super) const BARS_H: f32 = 18.0;

const GRID_TOKENS: &[Tok] = &[
    Tok::Panel,
    Tok::Strip,
    Tok::StepOdd,
    Tok::StepOddLit,
    Tok::Highlight,
];

/// Where the caps stand in their cells: three points between two, nine between two beats
/// (at the board's 26.5 to a cell; narrower cells, in proportion).
#[derive(Copy, Clone, Debug)]
pub(super) struct Caps {
    step_w: f32,
    row_h: f32,
    per_beat: f32,
    pub gap: f32,
}

impl Caps {
    pub fn of(step_w: f32, row_h: f32, per_beat: usize) -> Caps {
        Caps {
            step_w,
            row_h,
            per_beat: per_beat.max(1) as f32,
            gap: (step_w * 0.115).clamp(0.25, 3.0),
        }
    }

    pub fn step_w(&self) -> f32 {
        self.step_w
    }

    /// Big enough to show a step's edge, its level, its figure.
    pub fn full(&self) -> bool {
        self.step_w >= 11.0 && self.row_h >= 14.0
    }

    /// Big enough to show the unlit ones at all.
    pub fn cells(&self) -> bool {
        self.step_w >= 4.0
    }

    /// A cap's height: the row's less ten, never under seven tenths of it.
    pub fn height(&self) -> f32 {
        (self.row_h - 10.0).max(self.row_h * 0.7)
    }

    /// The cap of the beat's `i`th step, in its cell.
    pub fn cap(&self, cell: Rect, i: usize) -> Rect {
        let part = 2.0 * self.gap / self.per_beat;
        let left = cell.left() + 1.5 * self.gap - part * i as f32;
        let w = (self.step_w - self.gap - part).max(0.5);
        Rect::from_min_size(
            pos2(left, cell.center().y - self.height() * 0.5),
            vec2(w, self.height()),
        )
    }
}

/// The colours of a channel's steps in a plain or a tinted beat.
#[derive(Copy, Clone, Debug)]
pub(super) struct StepInk {
    pub off: Color32,
    pub lit: Color32,
    /// The lit top edge of the level.
    pub edge: Color32,
    pub muted: Color32,
}

impl StepInk {
    /// `hue` as the desk wears it ([`Desk::hue`]); `even`: a tinted beat; `chosen`: on the
    /// chosen row, whose unlit steps are lifted off its ground as the others' are.
    pub fn of(
        d: &Desk,
        hue: Color32,
        colour: StepColour,
        (even, chosen): (bool, bool),
        t: &Tokens,
    ) -> StepInk {
        let k = d.track(hue);
        let (lit, edge) = match colour {
            StepColour::Accent => (d.step_lit, d.step_edge),
            StepColour::Channel => (k.step_lit, k.step_edge),
        };
        let off = if even { k.beat } else { opaque(t.step_odd) };
        StepInk {
            off: if chosen { d.on_chosen(off) } else { off },
            lit,
            edge,
            muted: k.step_muted,
        }
    }
}

/// A drummer's figure on a step (round 47's techniques): its grace ticks, or a roll.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(super) enum Figure {
    Graces(usize),
    Roll,
    /// r48:motor — a note that repeats: its strikes.
    Strikes(usize),
}

/// The figure of a note, if it carries one.
pub(super) fn figure(n: &cantus_core::Note) -> Option<Figure> {
    if let Some(k) = n.step.map(|p| usize::from(p.repeat)).filter(|k| *k > 1) {
        return Some(Figure::Strikes(k)); // r48:motor
    }
    let (id, _) = cantus_core::rudiment::of(n.tech.as_ref())?;
    Some(if id == tech::ROLL {
        Figure::Roll
    } else {
        Figure::Graces(cantus_core::rudiment::graces_of(id))
    })
}

/// How round a cap's corners are.
fn round(r: Rect, s: &Style) -> f32 {
    s.r(3.0).min(r.width() * 0.25).min(r.height() * 0.25)
}

/// An unlit step.
pub(super) fn idle(b: &mut Brush, r: Rect, ink: &StepInk, s: &Style) {
    if r.width() < 6.0 {
        b.rect(r, Fill::Solid(ink.off));
    } else {
        b.rrect(r, round(r, s), Fill::Solid(ink.off));
    }
}

/// A lit step, over its unlit one: filled from the foot to its velocity (`level`, 0…1),
/// the level's top edge lit, its figure drawn in it.
pub(super) fn lit(
    b: &mut Brush,
    r: Rect,
    level: f32,
    muted: bool,
    figure: Option<Figure>,
    ink: &StepInk,
    s: &Style,
) {
    let (c, edge) = if muted {
        (ink.muted, ink.muted)
    } else {
        (ink.lit, ink.edge)
    };
    if r.width() < 6.0 {
        b.rect(r, Fill::Solid(c));
        return;
    }
    let px = b.px();
    let h = (r.height() * level.clamp(0.0, 1.0)).clamp(3.0f32.min(r.height()), r.height());
    let top = b.snap(r.bottom() - h);
    let rad = round(r, s);
    let block = |b: &mut Brush, x0: f32, x1: f32, rad: f32| {
        let q = b.snap_rect(Rect::from_min_max(pos2(x0, top), pos2(x1, r.bottom())));
        b.rrect(q, rad.min(q.width() * 0.5), Fill::Solid(c));
        let inset = rad.min(q.width() * 0.5) * 0.5;
        b.hline(
            q.left() + inset,
            q.right() - inset,
            q.top() + 0.5 * px,
            px,
            edge,
        );
    };
    match figure {
        None => block(b, r.left(), r.right(), rad),
        Some(Figure::Graces(n)) => {
            // Each grace a thin tick as tall as it is soft, then the stroke itself.
            let (w, gap) = if r.width() >= 14.0 {
                (s.s(3.0), s.s(2.0))
            } else {
                (px, px)
            };
            let gh = (h * 0.45).max(3.0);
            let mut x = r.left();
            for _ in 0..n {
                let q = Rect::from_min_size(pos2(x, r.bottom() - gh), vec2(w, gh));
                b.rrect(b.snap_rect(q), w * 0.25, Fill::Solid(c));
                x += w + gap;
            }
            block(b, x.min(r.right() - 2.0 * px), r.right(), rad);
        }
        Some(f @ (Figure::Roll | Figure::Strikes(_))) => {
            let most = if r.width() >= 18.0 { 4 } else { 2 };
            let n = match f {
                Figure::Strikes(k) => k.clamp(2, if r.width() >= 14.0 { 4 } else { most }),
                _ => most,
            };
            let gap = px.max(s.s(1.0));
            let w = (r.width() - gap * (n - 1) as f32) / n as f32;
            for i in 0..n {
                let x = r.left() + (w + gap) * i as f32;
                block(b, x, x + w, rad * 0.5);
            }
        }
    }
}

/// r48:motor — a lit step that may not play (ADR 0188): a corner of its fill cut away at
/// the top right, in the unlit step's colour.
pub(super) fn notch(b: &mut Brush, r: Rect, level: f32, ink: &StepInk, s: &Style) {
    let h = (r.height() * level.clamp(0.0, 1.0)).clamp(3.0f32.min(r.height()), r.height());
    let top = b.snap(r.bottom() - h);
    let cut = s.s(7.0).min(r.width() * 0.5);
    let drop = cut.min(h);
    // The cap's own round corner stays outside it.
    let rad = round(r, s).min(drop);
    let pts = [
        pos2(r.right() - cut, top),
        pos2(r.right() - rad, top),
        pos2(r.right(), top + rad),
        pos2(r.right(), top + drop),
    ];
    b.polygon(&pts, ink.off);
}

/// A channel's raised key: its face from the light to the foot, a lit top edge.
pub(super) fn key(b: &mut Brush, r: Rect, face: &KeyFace, s: &Style) {
    let rad = s.r(3.0);
    b.rrect(r, rad, Fill::V(face.high, face.low));
    let px = b.px();
    let (x0, x1) = (r.left() + rad * 0.75, r.right() - rad * 0.75);
    b.hline(x0, x1, r.top() + 0.5 * px, px, face.shine);
    b.hline(x0, x1, r.bottom() - 0.5 * px, px, face.foot);
}

/// How the steps fall into beats: a step's place in its beat, whether the beat is a tinted
/// one, whether a bar starts there.
pub(super) struct Beats {
    map: std::sync::Arc<cantus_core::TempoMap>,
    several: bool,
    per_beat: usize,
    per_bar: usize,
    step: Ticks,
    start: Ticks,
}

impl Beats {
    pub fn of(app: &CantusApp, pattern: &Pattern) -> Beats {
        let ts = app.project().time_signature;
        let map = crate::views::bars::map(app.project());
        Beats {
            several: !map.is_one_metre(),
            map,
            per_beat: (ts.ticks_per_beat().0 / pattern.step.0).max(1) as usize,
            per_bar: (ts.ticks_per_bar().0 / pattern.step.0).max(1) as usize,
            step: pattern.step,
            start: pattern.start,
        }
    }

    fn tick(&self, step: usize) -> Ticks {
        self.start + self.step * step as i64
    }

    pub fn per_beat(&self) -> usize {
        self.per_beat
    }

    /// The step's place in its beat.
    pub fn place(&self, step: usize) -> usize {
        step % self.per_beat
    }

    /// Whether the step's beat is the second or fourth of its bar.
    pub fn even(&self, step: usize) -> bool {
        if self.several {
            self.map.bbt(self.tick(step)).1 % 2 == 0
        } else {
            (step / self.per_beat) % 2 == 1
        }
    }

    pub fn bar(&self, step: usize) -> bool {
        if self.several {
            crate::views::bars::is_bar_line(&self.map, self.tick(step))
        } else {
            step.is_multiple_of(self.per_bar)
        }
    }
}

/// Whether a row is the chosen one: its channel's the selected track (a kit's pad: the
/// selected pad).
pub(super) fn chosen(
    app: &CantusApp,
    track: &cantus_core::Track,
    row: &RackRow,
    axis: Option<&Axis>,
) -> bool {
    app.selected_track == Some(track.id)
        && match row.kind {
            RowKind::Track => row.lane.is_some() || axis.is_some_and(|a| a.len() != 1),
            RowKind::Pad => {
                let Some(pitch) = axis.map(|a| a.pitch(row.lane.unwrap_or(0))) else {
                    return false;
                };
                match track.instrument.pulsus() {
                    Some(k) => k.index_of_pitch(pitch) == Some(app.rack.selected_pad),
                    // r48:kits — any other kit's: the drum grid's chosen row.
                    None => app.piano_roll.drum_row == Some((track.id, pitch)),
                }
            }
        }
}

/// A row's ground: the panel; lifted under the pointer; lifted more, its own colour, when
/// it is the chosen one.
pub(super) fn ground(d: &Desk, t: &Tokens, chosen: bool, hovered: bool) -> Color32 {
    if chosen {
        d.rack_selected
    } else if hovered {
        opaque(t.strip)
    } else {
        opaque(t.panel)
    }
}

/// What the grid is drawn from this frame.
pub(super) struct Scene<'a> {
    pub app: &'a CantusApp,
    pub geo: &'a RackGeometry,
    pub pattern: &'a Pattern,
    pub axes: &'a [Axis],
    /// The step sounding now.
    pub playing: Option<usize>,
    /// The step the playhead is on, playing or not.
    pub mark: Option<usize>,
    /// The row under the pointer.
    pub hovered: Option<usize>,
    pub colour: StepColour,
    pub beats: Beats,
    pub caps: Caps,
    pub d: &'a Desk,
}

impl Scene<'_> {
    /// The cap of a step of row `ri`.
    pub fn cap(&self, ri: usize, step: usize) -> Rect {
        self.caps
            .cap(self.geo.cell(ri, step), self.beats.place(step))
    }

    /// Where on the screen a point of the pattern is, `at` in steps from its start: the
    /// caps' own places, so a note begins and ends where the steps do. `end`: the point is
    /// where something ends.
    fn x(&self, ri: usize, at: f32, end: bool) -> f32 {
        let step = if end {
            (at.ceil() - 1.0).max(0.0)
        } else {
            at.floor().max(0.0)
        };
        let c = self.cap(ri, step as usize);
        c.left() + (at - step) * c.width()
    }

    /// Whether the row shows its channel's notes or sound in place of steps.
    pub fn previews(&self, row: &RackRow) -> bool {
        super::previews(self.app, self.pattern, row)
    }
}

/// The grid: every row's ground, the playing column, every row's music.
pub(super) fn grid(b: &mut Brush, sc: &Scene<'_>, grid: Rect, at: &mut Vec<Ticks>, s: &Style) {
    let t = &s.t;
    let grid = b.snap_rect(grid);
    b.register(grid, "rack_grid", GRID_TOKENS, &[]);
    b.rect(grid, Fill::Solid(opaque(t.panel)));
    let geo = sc.geo;
    let first = geo.scroll_steps.floor().max(0.0) as usize;
    let visible = (grid.width() / geo.step_w).ceil() as usize + 2;
    let last = (first + visible).min(sc.pattern.count);
    let play = sc.playing.filter(|p| *p >= first && *p < last);
    sc.app.rack.audio_columns.set(0);
    for (ri, row) in geo.rows.iter().enumerate() {
        if row.top + row.height + row.lane_h < grid.top() || row.top > grid.bottom() {
            continue;
        }
        let Some(track) = sc.app.project().tracks.get(row.track) else {
            continue;
        };
        let axis = sc.axes.get(row.track);
        let face = ground(
            sc.d,
            t,
            chosen(sc.app, track, row, axis),
            sc.hovered == Some(ri),
        );
        let band = Rect::from_min_max(
            pos2(grid.left(), row.top),
            pos2(grid.right(), row.top + row.height),
        );
        if face != opaque(t.panel) {
            b.rect(line_under(b, band), Fill::Solid(face));
        }
        let lane = Rect::from_min_max(
            pos2(grid.left(), row.top + row.height),
            pos2(grid.right(), row.top + row.height + row.lane_h),
        );
        if row.lane_h > 0.0 {
            b.rect(line_under(b, lane), Fill::Solid(sc.d.lane));
        }
        // The one playing column, through the row and its lane.
        if let Some(step) = play {
            let cap = sc.cap(ri, step);
            let e = 2.0 / 3.0 * sc.caps.gap;
            for (r, under) in [(band, face), (lane, sc.d.lane)] {
                if r.height() > 0.0 {
                    let col = Rect::from_min_max(
                        pos2(cap.left() - e, r.top()),
                        pos2(cap.right() + e, r.bottom()),
                    );
                    let lit = mix(under, opaque(t.highlight), 0.06);
                    b.rect(line_under(b, col), Fill::Solid(lit));
                }
            }
        }
        bar_lines(b, sc, band, (first, last));
        let hue = sc.d.hue(crate::theme::track_color(track.color));
        let k = sc.d.track(hue);
        match row.lane {
            None => hits(b, sc, ri, &k, grid, at, s),
            Some(ANY_PITCH) if sc.previews(row) => {
                preview(b, sc, ri, &k, (first, last), grid, at, s)
            }
            Some(_) => steps(b, sc, ri, hue, (first, last), at, s),
        }
        if row.lane_h > 0.0 {
            super::lane::bars(b, sc, ri, lane, (first, last), at, s);
        }
    }
    more(b, sc, grid, s);
}

/// A row's rectangle less the hair of the panel that parts it from the next.
pub(super) fn line_under(b: &Brush, r: Rect) -> Rect {
    let r = b.snap_rect(r);
    Rect::from_min_max(r.min, pos2(r.right(), r.bottom() - b.px()))
}

/// A faint line where a bar starts, in the beats' gap.
fn bar_lines(b: &mut Brush, sc: &Scene<'_>, band: Rect, (first, last): (usize, usize)) {
    for step in first.max(1)..last {
        if sc.beats.bar(step) {
            let x = sc.geo.cell(0, step).left();
            b.vline(
                b.snap_mid(x),
                band.top(),
                band.bottom(),
                b.px(),
                sc.d.rack_bar,
            );
        }
    }
}

/// More steps than the window shows: the ground fades over the ones the edge cuts, on the
/// side they go on.
fn more(b: &mut Brush, sc: &Scene<'_>, grid: Rect, s: &Style) {
    let ground = opaque(s.t.panel);
    let w = s.s(16.0);
    let clear = with_alpha(ground, 0.0);
    let geo = sc.geo;
    let end = geo.grid_left + (geo.steps as f32 - geo.scroll_steps) * geo.step_w;
    if geo.scroll_steps > 0.05 {
        let r = Rect::from_min_max(grid.min, pos2(grid.left() + w, grid.bottom()));
        b.hrect(r, &[(0.0, ground), (1.0, clear)]);
    }
    if end > grid.right() + 2.0 {
        let r = Rect::from_min_max(pos2(grid.right() - w, grid.top()), grid.max);
        b.hrect(r, &[(0.0, clear), (1.0, ground)]);
    }
}
