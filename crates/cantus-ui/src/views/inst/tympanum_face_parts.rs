//! r51 faces8 — the parts of the polished *Proscenium* (the approved board
//! `docs/round51/faces8/tympanum-A*`, its code `tools/design/r51faces8/tympanum.py`): a
//! value in its well, the slider with a 4-pt track and a 14-pt thumb, a real switch, the
//! footlight knob at the board's size with its name over it and its value in a well under
//! it, words and a paragraph at a size of their own (nothing under 11 pt).
//!
//! The gestures are the cards' own ([`cards::knob_input`], [`cards::bar_input`],
//! [`cards::switch_input`]): the same ids, one command a gesture, the same menus. Only the
//! drawing is new. Colours from the theme's tokens through the mixer's palette and the
//! stage sheet's fittings: no literal colour.

use super::cards::{self, Num};
use super::iu;
use crate::app::CantusApp;
use crate::kit::color::{mix, with_alpha};
use crate::kit::knob::{self, KnobLook, KnobSize};
use crate::kit::skin::{stage_look as sheet, Weight};
use crate::kit::text::{self, Elide, Face, Policy, Role, Text};
use crate::kit::{with_brush, Brush, Fill, State, Style};
use crate::views::mixer::look::{Pal, W};
use cantus_core::{NativeSpec, TrackId};
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect};

/// The kit sets a value's unit this far after its number, at 100 %.
pub const UNIT_GAP: f32 = 3.5;
/// The slider's track and thumb, at 100 % (the board: a 4-px track, a 14-px thumb).
pub const TRACK: f32 = 4.0;
pub const THUMB: f32 = 14.0;
/// The switch, at 100 %.
pub const SWITCH: egui::Vec2 = egui::Vec2::new(30.0, 16.0);
/// The knobs as far across as the board measures them, track included, at 100 %.
pub const SOUND_KNOB: f32 = 43.0;
/// r51 faces8 fix: the Kit's 32 (the board's 41 left 4 pt over the names and 3 under the
/// wells in the 77-pt console; the coordinator's ruling: at least 8 each side).
pub const KIT_KNOB: f32 = 32.0;

/// The board's mono, `size` points: at 500 (`Words::mono_strong`) when `strong`, else at
/// the readout role's own weight (`Words::mono`, the board's 400): its lettering and scale.
fn mono(s: &Style, size: f32, strong: bool) -> (Face, f32) {
    let role = Role::Value;
    let extra = -role.tracking() / role.size() * 1000.0;
    (
        Face {
            letters: strong.then_some((Weight::Medium, false)),
            tracking_milli: extra.round() as i16,
            mono: true,
        },
        s.tk() * size / role.size(),
    )
}

/// How wide `t` is set in the board's mono at 500, `size` points.
pub fn mono_width(ctx: &egui::Context, s: &Style, t: &str, size: f32) -> f32 {
    let (face, k) = mono(s, size, true);
    let tx = Text::new(t, Role::Value, Color32::PLACEHOLDER).caps(false);
    text::measure_face(ctx, &tx, k, face).x
}

/// The box a line of `size` points stands in with its baseline at `y`, from `x0` to `x1`
/// (the convention `look::say` sets words by, so a number and its unit share a baseline).
fn line_box(s: &Style, x0: f32, x1: f32, y: f32, size: f32) -> Rect {
    let h = size * 1.6 * s.tk();
    let cy = y - size * 0.36 * s.k;
    Rect::from_min_max(pos2(x0, cy - h * 0.5), pos2(x1, cy + h * 0.5))
}

/// `t` in the board's mono (at 500 when `strong`) with its baseline at `y`, from `x` by
/// `align`'s x, in a box `room` wide.
#[allow(clippy::too_many_arguments)]
pub fn mono_say(
    b: &mut Brush,
    s: &Style,
    t: &str,
    (x, y): (f32, f32),
    align: Align2,
    room: f32,
    size: f32,
    color: Color32,
    strong: bool,
) {
    let x0 = match align.x() {
        egui::Align::Min => x,
        egui::Align::Center => x - room * 0.5,
        egui::Align::Max => x - room,
    };
    let r = line_box(s, x0, x0 + room, y, size);
    let (face, k) = mono(s, size, strong);
    let tx = Text::new(t, Role::Value, color)
        .caps(false)
        .align(Align2([align.x(), egui::Align::Center]))
        .policy(Policy::Elide(Elide::End));
    let _ = text::paint_face(b, r, &tx, k, face);
}

/// Where the baseline of `size`-point words centred down `r` falls.
pub fn baseline_in(s: &Style, r: Rect, size: f32) -> f32 {
    r.center().y + size * 0.36 * s.k
}

/// r51 faces8 reading pass — where a slider drawn from `x0` to `x1` lets its thumb's centre
/// go: half a thumb in from each end, so the thumb at an end never passes the slider's
/// room (it reached 7 pt past it, into the well beside it and the panel's margin).
pub fn travel(s: &Style, x0: f32, x1: f32) -> (f32, f32) {
    let rad = s.s(THUMB) * 0.5;
    (x0 + rad, x1 - rad)
}

/// r51 faces8 reading pass — how wide `num`'s longest reading is in a well (the number in
/// the mono at `size`, the gap and its unit at 11): its ends and its default, the longest
/// a value of this range can print, so a well sized by it never cuts a «−96.0 dB».
pub fn widest(ctx: &egui::Context, s: &Style, num: &cards::Num, size: f32) -> f32 {
    let uw = if num.unit.is_empty() {
        0.0
    } else {
        crate::views::mixer::look::width_of(ctx, s, num.unit, 11.0, W::Regular) + s.s(UNIT_GAP)
    };
    [num.min, num.max, num.default, (num.min + num.max) * 0.5]
        .iter()
        .map(|&v| mono_width(ctx, s, &num.text(v).0, size))
        .fold(0.0, f32::max)
        + uw
}

/// r51 faces8 reading pass — a row of cells, each holding a centred name (`.0` wide) over a
/// centred well (`.1` wide): every cell at least `least` and as wide as both, then grown
/// pair by pair until neighbouring names and neighbouring wells stand `gap` apart. Growing
/// a cell only widens its earlier pair's room, so one pass from the left settles the row.
/// Returns each cell's width (add the row's spare room equally, and a well may grow by the
/// same share: its sides keep their room).
pub fn cell_widths(parts: &[(f32, f32)], least: f32, gap: f32) -> Vec<f32> {
    let mut cw: Vec<f32> = parts.iter().map(|&(a, b)| least.max(a).max(b)).collect();
    for i in 1..cw.len() {
        let room = |cw: &[f32], k: usize| {
            let (a0, b0) = parts[k - 1];
            let (a1, b1) = parts[k];
            let names = (cw[k - 1] - a0) * 0.5 + (cw[k] - a1) * 0.5;
            let wells = (cw[k - 1] - b0) * 0.5 + (cw[k] - b1) * 0.5;
            names.min(wells)
        };
        let short = gap - room(&cw, i);
        if short > 0.0 {
            cw[i - 1] += short;
            cw[i] += short;
        }
    }
    cw
}

/// r51 faces8 — whether the engine does not hear `key` in the kit's present state
/// ([`super::def::idle_key`]): the control is then drawn out of use (the kit's disabled
/// state, its words in the dim ink, as the Delay's Feel keys with the free clock), keeps its
/// value and its gesture, and its help line says why.
pub fn idle(spec: &NativeSpec, key: &str) -> bool {
    super::def::idle_key(spec, key).is_some()
}

/// A value in its well (the board's `vwell`): a sunk ground with its edge, the number in
/// the mono at 500 (`size` points, ink 1 — ink 3 when `dim`, a control out of use) and its
/// unit (Regular 11, ink 3) 3.5 pt after it, the pair centred on one baseline.
pub fn value_well(b: &mut Brush, s: &Style, r: Rect, (n, u): (&str, &str), size: f32, dim: bool) {
    let p = Pal::of(s);
    let r = b.snap_rect(r);
    let rad = s.s(3.0);
    b.rrect(r, rad, Fill::Solid(p.well));
    b.rrect_stroke(r, rad, b.px(), p.edge);
    let nw = mono_width(b.ctx(), s, n, size);
    let (uw, gap) = if u.is_empty() {
        (0.0, 0.0)
    } else {
        (
            crate::views::mixer::look::width_of(b.ctx(), s, u, 11.0, W::Regular),
            s.s(UNIT_GAP),
        )
    };
    let x0 = r.center().x - (nw + gap + uw) * 0.5;
    let y = baseline_in(s, r, size);
    mono_say(
        b,
        s,
        n,
        (x0, y),
        Align2::LEFT_CENTER,
        nw + s.s(2.0),
        size,
        if dim { p.ink3 } else { p.ink1 },
        true,
    );
    if uw > 0.0 {
        crate::views::mixer::look::say(
            b,
            s,
            u,
            x0 + nw + gap,
            y,
            Align2::LEFT_BOTTOM,
            uw + s.s(4.0),
            11.0,
            W::Regular,
            p.ink3,
        );
    }
}

/// Where a parameter's default stands along its travel (a slider's fill starts there, as a
/// knob's arc does: at its default a slider shows no fill).
pub fn origin(spec: &NativeSpec, key: &str, num: Num) -> f32 {
    let (min, max, default) = match spec.kind.param(key) {
        Some(i) => (i.min, i.max, i.default),
        None => (num.min, num.max, num.default),
    };
    ((default - min) / (max - min).max(1e-6)).clamp(0.0, 1.0)
}

/// The board's slider from `x0` to `x1` along `cy`: a 4-pt track; the value's brass from
/// `from` (a share of the travel; `None`, none); a 14-pt thumb lit from above, its ring in
/// ink (the accent under the hand), a soft shadow under it.
pub fn slider(
    b: &mut Brush,
    s: &Style,
    (x0, x1, cy): (f32, f32, f32),
    pos: f32,
    from: Option<f32>,
    (hot, idle): (bool, bool),
) {
    let p = Pal::of(s);
    // Out of use (r51 faces8): the kit's disabled state — no value fill, the thumb at its
    // alpha — as the knobs draw it.
    let a = if idle {
        crate::kit::State::DISABLED.alpha()
    } else {
        1.0
    };
    let half = s.s(TRACK) * 0.5;
    let track = Rect::from_min_max(pos2(x0, cy - half), pos2(x1, cy + half));
    b.rrect(b.snap_rect(track), half, Fill::Solid(p.bar_track));
    let at = x0 + (x1 - x0) * pos.clamp(0.0, 1.0);
    if let Some(f) = from {
        let o = x0 + (x1 - x0) * f.clamp(0.0, 1.0);
        if !idle && (at - o).abs() > 0.5 {
            let fill = Rect::from_min_max(
                pos2(o.min(at), track.top()),
                pos2(o.max(at), track.bottom()),
            );
            b.rrect(b.snap_rect(fill), half, Fill::Solid(p.accent));
        }
    }
    let c = pos2(at, cy);
    let rad = s.s(THUMB) * 0.5;
    b.circle(
        c + vec2(0.0, s.s(1.0)),
        rad,
        Fill::Solid(with_alpha(sheet::STAGE_SHADE, 0.35 * a)),
    );
    b.circle(
        c,
        rad,
        Fill::V(
            sheet::HEAD_HI.gamma_multiply(a),
            sheet::CHROME_HI.gamma_multiply(a),
        ),
    );
    let ring = if hot && !idle {
        p.accent
    } else if p.dark {
        p.ink1
    } else {
        p.ink3
    };
    b.circle_stroke(c, rad - s.s(0.7), s.s(1.4), ring.gamma_multiply(a));
}

/// A real switch in `r` (the board's 30 × 16): its track bordered; on, the brass with the
/// thumb in the deck's ground at its right; off, the raised key's ground, its edge and its
/// thumb in ink 3 at its left.
pub fn switch(b: &mut Brush, s: &Style, r: Rect, on: bool, st: State) {
    let p = Pal::of(s);
    let a = st.alpha();
    let r = b.snap_rect(r);
    let rad = r.height() * 0.5;
    let thumb = rad - s.s(2.5);
    if on {
        let face = if st.hovered {
            mix(p.accent, p.ink1, 0.10)
        } else {
            p.accent
        };
        b.rrect(r, rad, Fill::Solid(face.gamma_multiply(a)));
        b.circle(
            pos2(r.right() - rad, r.center().y),
            thumb,
            Fill::Solid(s.t.device_ground.gamma_multiply(a)),
        );
    } else {
        let face = if st.hovered {
            mix(p.raised, p.ink1, 0.07)
        } else {
            p.raised
        };
        b.rrect(r, rad, Fill::Solid(face.gamma_multiply(a)));
        b.rrect_stroke(r, rad, s.s(1.2), p.ink3.gamma_multiply(a));
        b.circle(
            pos2(r.left() + rad, r.center().y),
            thumb,
            Fill::Solid(p.ink3.gamma_multiply(a)),
        );
    }
    if st.focused {
        b.rrect_stroke(r.expand(s.s(2.0)), rad + s.s(2.0), s.s(1.5), s.t.focus);
    }
}

/// A row with its words at the left (Regular 12, ink 1) and a real switch at its right,
/// `key` turned between `values` (`exact`: on only at the `on` value itself) — the
/// experimental models' rows.
#[allow(clippy::too_many_arguments)]
pub fn switch_row(
    app: &mut CantusApp,
    ui: &egui::Ui,
    track: TrackId,
    spec: &NativeSpec,
    s: &Style,
    r: Rect,
    key: &str,
    label: &str,
    tip: &'static str,
    values: (f32, f32),
    exact: bool,
) {
    let p = Pal::of(s);
    let (resp, on) = cards::switch_input(app, ui, track, spec, r, key, false, tip, values, exact);
    let mut st = State::of(&resp, on);
    st.disabled = idle(spec, key);
    let ink = if st.disabled { p.ink3 } else { p.ink1 };
    with_brush(ui.painter(), |b| {
        let sw = Rect::from_min_size(
            pos2(
                r.right() - s.s(SWITCH.x),
                r.center().y - s.s(SWITCH.y) * 0.5,
            ),
            SWITCH * s.k,
        );
        let lr = Rect::from_min_max(r.min, pos2(sw.left() - s.s(8.0), r.bottom()));
        iu::words(b, s, label, lr, Align2::LEFT_CENTER, 12.0, W::Regular, ink);
        switch(b, s, sw, on, st);
    });
}

/// What a knob is bound to.
pub struct Bound<'a> {
    pub key: &'a str,
    pub label: &'a str,
    pub num: Num,
}

/// Where a knob's parts stand (screen): its name's box, its centre and how far across it
/// is (track included), its value's well and the value's size.
pub struct Place {
    pub name: Rect,
    pub c: Pos2,
    pub across: f32,
    pub well: Rect,
    pub size: f32,
}

/// The footlight knob as the board draws it: the kit's 44-pt ring scaled to `across`
/// (Sound 43, Kit 41), its name over it (Regular 11.5, ink 1), its value in a well under
/// it. The gesture is the cards' ([`cards::knob_input`]).
#[allow(clippy::too_many_arguments)]
pub fn knob(
    app: &mut CantusApp,
    ui: &egui::Ui,
    track: TrackId,
    spec: &NativeSpec,
    s: &Style,
    k: Bound<'_>,
    at: Place,
) {
    let p = Pal::of(s);
    let side = at.across + s.s(6.0);
    let hit = Rect::from_center_size(at.c, vec2(side, side));
    let cards::KnobIn {
        resp,
        pos,
        origin,
        n,
        u,
    } = cards::knob_input(app, ui, track, spec, hit, k.key, k.label, k.num);
    let mut st = State::of(&resp, false);
    st.disabled = idle(spec, k.key);
    with_brush(ui.painter(), |b| {
        iu::words(
            b,
            s,
            k.label,
            at.name,
            Align2::CENTER_CENTER,
            11.5,
            W::Regular,
            if st.disabled { p.ink3 } else { p.ink1 },
        );
        let ks = s.scaled(at.across / KnobSize::Ml.diameter());
        knob::paint(b, at.c, &ks, st, &KnobLook::new(KnobSize::Ml, pos, origin));
        value_well(b, s, at.well, (&n, &u), at.size, st.disabled);
    });
}

/// A short paragraph at `size` points (Regular, the label's face), broken at spaces, its
/// first baseline at `y` from `x`, `width` wide, its lines `pitch` apart (the board's);
/// returns how many lines it took.
#[allow(clippy::too_many_arguments)]
pub fn prose(
    b: &mut Brush,
    ui: &egui::Ui,
    s: &Style,
    (x, y): (f32, f32),
    width: f32,
    t: &str,
    (size, pitch): (f32, f32),
    color: Color32,
) -> usize {
    let role = Role::Label;
    let k = s.tk() * size / role.size();
    let lines = crate::kit::prose::wrap(ui.ctx(), t, role, k, width);
    for (i, line) in lines.lines.iter().enumerate() {
        crate::views::mixer::look::say(
            b,
            s,
            line,
            x,
            y + s.s(pitch) * i as f32,
            Align2::LEFT_CENTER,
            width,
            size,
            W::Regular,
            color,
        );
    }
    lines.lines.len()
}

/// `items` laid in lines no wider than `width` at `size` (Regular), broken only between
/// them, each but the last followed by a comma: «Heard by» never parts a mic's name.
pub fn list_lines(
    ui: &egui::Ui,
    s: &Style,
    items: &[String],
    width: f32,
    size: f32,
) -> Vec<String> {
    let mut lines = Vec::new();
    let mut cur = String::new();
    for (i, it) in items.iter().enumerate() {
        let piece = if i + 1 < items.len() {
            format!("{it},")
        } else {
            it.clone()
        };
        let next = if cur.is_empty() {
            piece.clone()
        } else {
            format!("{cur} {piece}")
        };
        if !cur.is_empty() && iu::width(ui, s, &next, size, W::Regular) > width {
            lines.push(std::mem::replace(&mut cur, piece));
        } else {
            cur = next;
        }
    }
    if !cur.is_empty() {
        lines.push(cur);
    }
    lines
}

/// `t` split in two lines where the halves are closest in width (the board's switches'
/// words), and the wider half's width; one word stays one line. Only the answer allocates.
pub fn two_lines(ui: &egui::Ui, s: &Style, t: &str, size: f32) -> (String, Option<String>, f32) {
    let w = |x: &str| iu::width(ui, s, x, size, W::Regular);
    let best = t
        .match_indices(' ')
        .map(|(i, _)| (w(&t[..i]).max(w(&t[i + 1..])), i))
        .min_by(|a, b| a.0.total_cmp(&b.0));
    match best {
        Some((m, i)) => (t[..i].to_string(), Some(t[i + 1..].to_string()), m),
        None => (t.to_string(), None, w(t)),
    }
}
