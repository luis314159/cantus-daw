//! The glass: the sound standing on the curve's own floor — what is left under the level the
//! unit gives, what is taken away over it — under two lines, the shape as it is drawn (fine)
//! and the level it gives with Depth and Smoothing (bold); the points, the time, the song's
//! beat where Offset puts it, and where the unit is now (`tools/design/r51polish/fluctus.py`,
//! `glass`). Every reading is of one frame (`Now`), and none is drawn once they stop.

use super::super::curve::Grab;
use super::super::{curve_points, State};
use super::draw::{self, grid_steps, Plot};
use super::parts::{arrow, board_x, cap, cap_width, disc, keys, over_two, under};
use super::parts::{Keys, Mark, Pen, Sign};
use super::sound::COLS;
use super::strip::note_at;
use super::{Editor, GRIDS};
use crate::kit::color::with_alpha;
use crate::kit::hint::{self, Caps};
use crate::kit::skin::Weight;
use crate::kit::text::Src;
use crate::kit::{with_brush, Brush, Fill};
use crate::views::fx::board::Words;
use crate::views::fx::host::FxHost;
use crate::views::fx::{board_parts as parts, frame};
use cantus_dsp::fluctus::{FluctusSettings, Trigger};
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect, Sense};
use std::fmt::Write as _;

/// The glass; the plot in it: two cycles across, 100 % to 0 % down.
const GLASS: (f32, f32, f32, f32) = (210.0, 90.0, 762.0, 338.0);
const PX: (f32, f32) = (266.0, 958.0);
const TOP: f32 = 138.0;
const BOT: f32 = 400.0;
/// The title row: its baseline, its keys' top and height, the title's left end.
const TITLE: f32 = 111.0;
const KEYS: (f32, f32) = (96.0, 22.0);
const LEFT: f32 = 222.0;
/// The row's words: size and track; and the scale's right end.
const SAID: (f32, f32) = (11.0, 0.06);
const SCALE: f32 = 250.0;
/// The grid's keys, the tools' and the last key's right end.
const GRID: [f32; 7] = [36.0, 34.0, 34.0, 38.0, 38.0, 42.0, 48.0];
const TOOLS: f32 = 112.0;
const ENDS: f32 = 960.0;

/// The draw tools' words (ADR 0196): select, pencil, line, random.
const TOOL_KEYS: [&str; 4] = [
    "fluctus.tool.0",
    "fluctus.tool.1",
    "fluctus.tool.2",
    "fluctus.tool.3",
];

/// The glass with everything on it, and the pointer's work on the curve.
pub(super) fn glass(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    pen: Pen<'_>,
    fs: &FluctusSettings,
    cb: f32,
) {
    let (m, p) = (pen.m, pen.p);
    let k = m.k;
    let r = m.r(GLASS.0, GLASS.1, GLASS.2, GLASS.3);
    let mut after = Rect::NOTHING;
    let tools_at = with_brush(ui.painter(), |b| {
        b.rrect(r.expand(k), 6.0 * k, Fill::Solid(p.black));
        b.rrect(r, 5.0 * k, Fill::V(p.gl_t, p.gl_b));
        let light = with_alpha(p.white, if p.light { 0.9 } else { 0.10 });
        under(b, r, 6.0, 1.4, light, k);
        // The light along the glass's head, under its words.
        let head = m.r(GLASS.0, GLASS.1, GLASS.2, 30.0);
        let sheen = Fill::V(with_alpha(p.white, 0.05), with_alpha(p.white, 0.0));
        b.rrect(head, 5.0 * k, sheen);
        title_row(b, pen, fs, &mut after)
    });
    if ui.rect_contains_pointer(m.r(LEFT, KEYS.0, tools_at - LEFT, KEYS.1)) {
        lines_tip(ui);
    }
    // After is the shape's alone: its tip says Output is left out (r51 faces8 fix).
    if ui.rect_contains_pointer(after) {
        let name = frame::tr("fluctus.after");
        hint::set_text(ui.ctx(), name, frame::tr("fluctus.after_tip"), Caps::NONE);
    }
    row_keys(host, st, ui, pen, tools_at, cb);
    let plot = Plot {
        r: Rect::from_min_max(m.p(PX.0, TOP), m.p(PX.1, BOT)),
    };
    st.face.hits.plot = plot.r;
    st.plot = Some(plot.r);
    let id = ui.id().with("fluctus-face-curve");
    let resp = ui.interact(plot.r, id, Sense::click_and_drag());
    draw::edit(host, st, ui, &resp, plot, fs, cb, k);
    // What is drawn is what is now set (the edit above may have moved it).
    let fs = cantus_engine::fx::fluctus::settings(host.spec());
    let selected = super::super::curve::marked_point(st, &fs);
    let ed = &mut st.face;
    let span_ms = ed.span_ms(cb);
    ed.level.follow(&fs, span_ms);
    with_brush(&ui.painter_at(r), |b| {
        rulings(b, pen, plot, &fs, grid_steps(ed.grid, cb));
        left_and_taken(b, pen, plot, ed);
        floor(b, pen, plot, &fs, &mut ed.buf);
        // The time's ticks and marks before the curve and its points (r51 faces8 fix: the
        // tick at 0 crossed point 1's disc, drawn over it, under its «1»).
        time(b, pen, plot, &fs, cb, &mut ed.buf);
        lines(b, pen, plot, ed);
        stroke(b, pen, plot, ed);
        points(b, pen, plot, &fs, selected);
        head(b, pen, plot, ed);
    });
    if st.drag == Some(Grab::Held) {
        // Why the drag does nothing.
        let name = frame::tr("fluctus.strip.tension");
        let why = frame::tr("fluctus.tension.idle");
        hint::set_text(ui.ctx(), name, why, Caps::NONE);
    } else if resp.hovered() {
        let at = ui.input(|i| i.pointer.hover_pos());
        let on_line = at.is_some_and(|at| {
            let near = draw::nearest(&fs, plot, at, k).is_some();
            let (u, _) = plot.u(at.x);
            let level = (plot.r.bottom() - at.y) / plot.r.height();
            !near && ed.level.off(u, level) * plot.r.height() < 5.0 * k
        });
        if on_line && ed.tool == 0 {
            lines_tip(ui);
        } else {
            let how = match ed.tool {
                0 => "fluctus.curve_how",
                tool => TOOL_KEYS[tool.min(3)],
            };
            let name = frame::tr("fluctus.title");
            hint::set_text(ui.ctx(), name, frame::tr(how), Caps::NONE);
        }
    }
}

/// Which line is which.
fn lines_tip(ui: &egui::Ui) {
    hint::set_text(ui.ctx(), frame::tr("fluctus.lines_tip"), "", Caps::NONE);
}

/// The title and what the sound's two colours are — or, at Depth 0, why nothing is shaped —
/// and the grid's name. Where the tools' keys start, x on the board; `after` is where After's
/// swatch and word stand (for its tip), nothing at Depth 0.
fn title_row(b: &mut Brush, pen: Pen<'_>, fs: &FluctusSettings, after: &mut Rect) -> f32 {
    let (m, p) = (pen.m, pen.p);
    let left = Align2::LEFT_CENTER;
    let grid = ENDS - GRID.iter().sum::<f32>();
    let end = Align2::RIGHT_CENTER;
    cap(
        b,
        pen,
        (grid - 9.0, TITLE),
        90.0,
        end,
        SAID,
        p.g_dim,
        "fluctus.grid",
    );
    let tools = grid - 9.0 - cap_width(b, pen, SAID, "fluctus.grid") - 14.0 - TOOLS;
    let room = tools - LEFT - 8.0;
    if fs.depth <= 0.0 {
        let words = Words::new(11.5, p.g_ink).strong();
        let said = Src::Key("fluctus.idle");
        words.put(b, pen.s, m, (LEFT, TITLE), room, left, said);
        return tools;
    }
    cap(
        b,
        pen,
        (LEFT, TITLE),
        room,
        left,
        SAID,
        p.g_dim,
        "fluctus.title",
    );
    let mut x = LEFT + cap_width(b, pen, SAID, "fluctus.title") + 18.0;
    let words = Words::new(11.5, p.g_label).weight(Weight::Medium);
    for (key, ink, edge) in [
        ("fluctus.before", p.taken, p.taken_edge),
        ("fluctus.after", p.pink, p.pink),
    ] {
        let swatch = m.r(x, TITLE - 9.5, 12.0, 10.5);
        b.rrect(swatch, m.k, Fill::Solid(with_alpha(ink, 0.6)));
        b.hline(swatch.left(), swatch.right(), swatch.top(), 1.6 * m.k, edge);
        let wide = parts::width(b, pen.s, m, &words, Src::Key(key));
        let at = (x + 17.0, TITLE);
        words.put(b, pen.s, m, at, wide + 4.0, left, Src::Key(key));
        if key == "fluctus.after" {
            *after = m.r(x, TITLE - 10.0, 17.0 + wide + 4.0, 20.0);
        }
        x += 17.0 + wide + 12.0;
    }
    tools
}

/// The draw tools — select, pencil and line, the one in use lit; random, which draws at once
/// (ADR 0196) — and the grid the points land on.
fn row_keys(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    pen: Pen<'_>,
    tools: f32,
    cb: f32,
) {
    const SIGNS: [Sign; 4] = [hand, pencil, line, die];
    let marks: [Mark; 4] = std::array::from_fn(|i| Mark::Sign(SIGNS[i], frame::tr(TOOL_KEYS[i])));
    let q = Keys {
        id: "fluctus-tool",
        at: (tools, KEYS.0, TOOLS, KEYS.1),
        widths: &[TOOLS / 4.0; 4],
        marks: &marks,
        on: Some(st.face.tool),
        size: 11.0,
        glass: true,
    };
    let (picked, resps) = keys(ui, pen, &q, &mut st.face.hits.tools);
    if let Some(i) = resps.iter().position(|r| r.hovered()) {
        let name = frame::tr("fluctus.draw");
        hint::set_text(ui.ctx(), name, frame::tr(TOOL_KEYS[i]), Caps::NONE);
    }
    match picked {
        Some(3) => draw::random(host, st, cb),
        Some(i) => {
            st.face.tool = i;
            st.face.stroke.clear();
        }
        None => {}
    }
    let marks = GRIDS.map(|(word, _)| {
        if word.starts_with("fluctus.") {
            Mark::Key(word)
        } else {
            Mark::Str(word)
        }
    });
    let wide = GRID.iter().sum::<f32>();
    let q = Keys {
        id: "fluctus-grid",
        at: (ENDS - wide, KEYS.0, wide, KEYS.1),
        widths: &GRID,
        marks: &marks,
        on: Some(st.face.grid),
        size: 11.0,
        glass: true,
    };
    let (picked, resps) = keys(ui, pen, &q, &mut st.face.hits.grid);
    if let Some(i) = picked {
        st.face.grid = i;
    }
    if resps.iter().any(|r| r.hovered()) {
        let name = frame::tr("fluctus.grid_name");
        hint::set_text(ui.ctx(), name, frame::tr("fluctus.grid_tip"), Caps::NONE);
    }
}

/// Whether the floor's own word stands where the scale's at `v` would (100, 50 or 0 %).
pub(super) fn takes_place(floor: f32, v: f32) -> bool {
    floor > 0.001 && floor < 0.999 && (floor - v).abs() < 0.06
}

/// The grid's steps (sixteenths of the cycle where it has none, or too many to read), the
/// cycles' starts brighter; the levels and their words.
fn rulings(b: &mut Brush, pen: Pen<'_>, plot: Plot, fs: &FluctusSettings, steps: f32) {
    let (m, p) = (pen.m, pen.p);
    let k = m.k;
    let steps = if steps > 0.0 && steps <= 32.0 {
        steps as usize
    } else {
        16
    };
    for i in 0..=2 * steps {
        let (ink, w) = if i % steps == 0 {
            (p.grid_hi, 1.2)
        } else {
            (p.grid, 1.0)
        };
        let x = plot.x(i as f32 / steps as f32);
        b.vline(x, plot.r.top(), plot.r.bottom(), w * k, ink);
    }
    let floor = 1.0 - fs.depth;
    let words = Words::new(11.0, p.g_dim).mono();
    // Whole figures: a number and its unit parted by a plain space are set as two.
    for (v, word) in [(1.0, "100\u{a0}%"), (0.5, "50\u{a0}%"), (0.0, "0\u{a0}%")] {
        let y = plot.y(v);
        let ink = if v == 0.5 { p.grid } else { p.grid_hi };
        b.hline(plot.r.left(), plot.r.right(), y, k, ink);
        if !takes_place(floor, v) {
            let at = (SCALE, BOT - (BOT - TOP) * v + 4.0);
            let end = Align2::RIGHT_CENTER;
            words.put(b, pen.s, m, at, 38.0, end, Src::Str(word));
        }
    }
}

/// The sound of a cycle, in both: what came in, its loudest at 100 %; what is left of it
/// under the level, in the curve's pink; what is taken away between the two.
fn left_and_taken(b: &mut Brush, pen: Pen<'_>, plot: Plot, ed: &Editor) {
    let Some((before, left)) = ed.sound.shares() else {
        return;
    };
    let p = pen.p;
    let foot = plot.r.bottom();
    let light = |v: f32| with_alpha(p.pink, 0.16 + 0.46 * v.clamp(0.0, 1.0));
    for cycle in 0..2 {
        // A column stands for its middle; the first and the last reach the cycle's ends.
        let x = |c: usize| {
            let u = match c {
                0 => 0.0,
                c if c == COLS - 1 => 1.0,
                c => (c as f32 + 0.5) / COLS as f32,
            };
            plot.x(cycle as f32 + u)
        };
        let over: [Pos2; COLS] = std::array::from_fn(|c| pos2(x(c), plot.y(before[c])));
        let under: [Pos2; COLS] = std::array::from_fn(|c| pos2(x(c), plot.y(left[c])));
        b.between(&over, &under, with_alpha(p.taken, 0.30));
        b.polyline(&over, pen.m.k, with_alpha(p.before_line, 0.75));
        b.grid(COLS, 2, |c, j| {
            if j == 0 {
                (under[c], light(left[c]))
            } else {
                (pos2(under[c].x, foot), light(0.0))
            }
        });
    }
}

/// The least Depth lets through: a dashed line, and its word on the scale in the curve's
/// pink.
fn floor(b: &mut Brush, pen: Pen<'_>, plot: Plot, fs: &FluctusSettings, buf: &mut String) {
    let (m, p) = (pen.m, pen.p);
    let k = m.k;
    let floor = 1.0 - fs.depth;
    if fs.depth <= 0.0 || !(0.001..0.999).contains(&floor) {
        return;
    }
    let y = plot.y(floor);
    let ends = [pos2(plot.r.left(), y), pos2(plot.r.right(), y)];
    b.dashed(&ends, k, with_alpha(p.pink, 0.65), 2.0 * k, 4.0 * k);
    let x = plot.r.left();
    let (tip, base) = (pos2(x - 3.0 * k, y), pos2(x - 9.0 * k, y));
    arrow(b, tip, base, 4.0 * k, p.pink);
    buf.clear();
    let _ = write!(buf, "{:.0}\u{a0}%", floor * 100.0);
    let at = (SCALE, BOT - (BOT - TOP) * floor + 4.0);
    let words = Words::new(11.0, p.pink).mono_strong();
    words.put(b, pen.s, m, at, 38.0, Align2::RIGHT_CENTER, Src::Str(buf));
}

/// The shape as it is drawn, fine; the level the unit gives with it, bold.
fn lines(b: &mut Brush, pen: Pen<'_>, plot: Plot, ed: &mut Editor) {
    let (p, k) = (pen.p, pen.m.k);
    let pts = &mut ed.pts;
    over_two(&ed.level.shape, plot, pts);
    b.polyline(pts, 1.3 * k, with_alpha(p.pink, 0.70));
    over_two(&ed.level.given, plot, pts);
    parts::bloom_line(b, pts, 3.6, p.pink, p.glow, k);
    b.polyline(pts, 5.0 * k, with_alpha(p.gl_b, 0.55));
    b.polyline(pts, 2.6 * k, p.pink);
}

/// A stroke being drawn (ADR 0196): the pencil's path, or the line dashed between its ends.
fn stroke(b: &mut Brush, pen: Pen<'_>, plot: Plot, ed: &mut Editor) {
    let (p, k) = (pen.p, pen.m.k);
    let pts = &mut ed.pts;
    pts.clear();
    pts.extend(ed.stroke.iter().map(|q| pos2(plot.x(q[0]), plot.y(q[1]))));
    let [first, .., last] = pts.as_slice() else {
        return;
    };
    if ed.tool == 1 {
        b.polyline(pts, 2.0 * k, p.cyan);
    } else {
        b.dashed(pts, 2.0 * k, p.cyan, 5.0 * k, 4.0 * k);
    }
    for end in [*first, *last] {
        b.dot(end, 4.0 * k, p.cyan);
    }
}

/// The points in both cycles: whole in the first, hollow in the second, where they are the
/// same points again; the chosen one larger, its number inside.
fn points(b: &mut Brush, pen: Pen<'_>, plot: Plot, fs: &FluctusSettings, chosen: Option<usize>) {
    let (p, k) = (pen.p, pen.m.k);
    let (pts, count) = curve_points(fs);
    let pts = &pts[..count];
    let at = |x: f32, y: f32| pos2(plot.x(x), plot.y(y));
    for (n, q) in pts {
        let (r, w) = if chosen == Some(*n) {
            (6.4, 2.0)
        } else {
            (4.2, 1.6)
        };
        b.dot(at(q.x + 1.0, q.y), r * k, p.gl_b);
        b.circle_stroke(at(q.x + 1.0, q.y), r * k, w * k, p.pink);
    }
    for (_, q) in pts.iter().filter(|(n, _)| chosen != Some(*n)) {
        b.dot(at(q.x, q.y), 5.0 * k, p.pink);
        b.circle_stroke(at(q.x, q.y), 5.0 * k, 1.4 * k, p.gl_b);
    }
    // The chosen one over its neighbours, so its number is always read.
    if let Some(i) = pts.iter().position(|(n, _)| chosen == Some(*n)) {
        let c = at(pts[i].1.x, pts[i].1.y);
        b.dot(c, 12.0 * k, with_alpha(p.pink, 0.30));
        disc(b, pen, c, i + 1, p.pink);
    }
}

/// Where the unit is now: its place, and the level it gives there.
fn head(b: &mut Brush, pen: Pen<'_>, plot: Plot, ed: &Editor) {
    let Some([u, level]) = ed.now.head else {
        return;
    };
    let (p, k) = (pen.p, pen.m.k);
    let (x, top) = (plot.x(u), plot.r.top());
    b.vline(x, top - 6.0 * k, plot.r.bottom(), 1.4 * k, p.cyan);
    let (tip, base) = (pos2(x, top - 4.0 * k), pos2(x, top - 10.0 * k));
    arrow(b, tip, base, 5.0 * k, p.cyan);
    let c = pos2(x, plot.y(level));
    b.dot(c, 5.0 * k, p.cyan);
    b.circle_stroke(c, 5.0 * k, 1.4 * k, p.gl_b);
}

/// Where the word of the beat's mark stands, in cycles of `wide` points: on the mark, or
/// clear of the ruler's nearest word (one every half cycle) by `need` points.
pub(super) fn beside_the_ruler(u: f32, wide: f32, need: f32) -> f32 {
    let tick = (u * 2.0).round() * 0.5;
    if (u - tick).abs() * wide >= need {
        u
    } else if u >= tick {
        tick + need / wide
    } else {
        tick - need / wide
    }
}

/// The time under the plot in note values, and — with an Offset — where the song's beat (or
/// the start a note or a hit gives) falls in each cycle.
fn time(b: &mut Brush, pen: Pen<'_>, plot: Plot, fs: &FluctusSettings, cb: f32, buf: &mut String) {
    let (m, p) = (pen.m, pen.p);
    let k = m.k;
    let (foot, y) = (plot.r.bottom(), BOT + 20.0);
    let mid = Align2::CENTER_CENTER;
    let words = Words::new(11.0, p.g_dim).mono();
    for q in 0..=4 {
        let x = plot.x(q as f32 * 0.5);
        b.vline(x, foot + 2.0 * k, foot + 5.0 * k, k, p.g_dim);
        buf.clear();
        note_at(q as f32 * 0.5, cb, buf);
        let at = (board_x(m, x), y);
        words.put(b, pen.s, m, at, 56.0, mid, Src::Str(buf));
    }
    let beat = fs.offset.rem_euclid(1.0);
    if beat < 1e-6 {
        return; // The beat is the cycle's start: nothing to say.
    }
    for cycle in [0.0, 1.0] {
        let x = plot.x(beat + cycle);
        let (tip, base) = (pos2(x, foot - 7.0 * k), pos2(x, foot + k));
        arrow(b, tip, base, 6.2 * k, p.gl_b);
        let (tip, base) = (pos2(x, foot - 5.4 * k), pos2(x, foot + 0.4 * k));
        arrow(b, tip, base, 4.6 * k, p.g_ink);
    }
    let key = if fs.trigger == Trigger::Sync {
        "fluctus.beat"
    } else {
        "fluctus.start"
    };
    let words = Words::new(11.0, p.g_ink).strong();
    let wide = parts::width(b, pen.s, m, &words, Src::Key(key));
    let u = beside_the_ruler(beat, (PX.1 - PX.0) * 0.5, wide * 0.5 + 24.0);
    let at = (board_x(m, plot.x(u)), y);
    words.put(b, pen.s, m, at, wide + 4.0, mid, Src::Key(key));
}

// ---- the tools' signs, round the middle of their key -------------------------------------

fn hand(b: &mut Brush, c: Pos2, ink: Color32, k: f32) {
    let at = |x: f32, y: f32| c + vec2(x, y) * k;
    // The arrow's head and its tail, each a convex piece.
    b.polygon(&[at(-3.5, -6.5), at(4.8, 1.5), at(-3.5, 5.0)], ink);
    let tail = [at(-0.8, 2.6), at(1.3, 1.8), at(3.4, 5.8), at(1.4, 6.8)];
    b.polygon(&tail, ink);
}

fn pencil(b: &mut Brush, c: Pos2, ink: Color32, k: f32) {
    let at = |x: f32, y: f32| c + vec2(x, y) * k;
    b.segment(at(-2.4, 2.4), at(4.4, -4.4), 3.2 * k, ink, false);
    b.polygon(&[at(-3.8, 1.6), at(-1.6, 3.8), at(-5.8, 5.8)], ink);
}

fn line(b: &mut Brush, c: Pos2, ink: Color32, k: f32) {
    let (a, z) = (c + vec2(-5.5, 4.5) * k, c + vec2(5.5, -4.5) * k);
    b.segment(a, z, 1.5 * k, ink, true);
    b.dot(a, 2.2 * k, ink);
    b.dot(z, 2.2 * k, ink);
}

fn die(b: &mut Brush, c: Pos2, ink: Color32, k: f32) {
    let r = Rect::from_center_size(c, vec2(12.0, 12.0) * k);
    b.rrect_stroke(r, 2.4 * k, 1.4 * k, ink);
    for d in [-2.8, 0.0, 2.8] {
        b.dot(c + vec2(d, d) * k, 1.2 * k, ink);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The floor's word takes the place of a scale's word it would stand on, and only then.
    #[test]
    fn the_floors_word_takes_the_place_of_one_too_near() {
        assert!(takes_place(0.04, 0.0));
        assert!(takes_place(0.45, 0.5));
        assert!(takes_place(0.95, 1.0));
        assert!(!takes_place(0.10, 0.0));
        assert!(!takes_place(0.55, 1.0));
        // At Depth 0 and at 100 % there is no floor to name: the scale is whole.
        assert!(!takes_place(1.0, 1.0));
        assert!(!takes_place(0.0, 0.0));
    }

    /// The beat's word stays clear of the ruler's nearest word on its own side.
    #[test]
    fn the_beats_word_stands_clear_of_the_rulers() {
        for i in 1..100 {
            let u = i as f32 / 100.0;
            let at = beside_the_ruler(u, 346.0, 38.0);
            for tick in [0.0f32, 0.5, 1.0] {
                assert!((at - tick).abs() * 346.0 > 37.9, "{u}: {at} at {tick}");
            }
            assert!((at - u).abs() * 346.0 < 38.1, "never far from its mark");
        }
    }
}
