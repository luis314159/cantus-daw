//! What Fluctus's face is built from: its cards, its wells and its keys — one key of several
//! in a sunk rail, on the plate or on the glass — as the board draws them
//! (`tools/design/r51polish/fluctus.py`, `card`, `well`, `keys`).

use super::draw::Plot;
use crate::kit::color::{mix, with_alpha};
use crate::kit::skin::boards::FluctusInk;
use crate::kit::skin::Weight;
use crate::kit::text::Src;
use crate::kit::{focus_ring, with_brush, Brush, Fill, State as Look, Style};
use crate::views::fx::board::{Map, Readout, Words};
use crate::views::fx::{board_parts as parts, frame};
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect, Sense};

/// What everything on the face is drawn with: the style, the board's places, the inks.
#[derive(Copy, Clone)]
pub(super) struct Pen<'a> {
    pub s: &'a Style,
    pub m: &'a Map,
    pub p: &'a FluctusInk,
}

impl Pen<'_> {
    /// The light on the lip under a well cut in the plate.
    pub fn lip(&self) -> Color32 {
        with_alpha(self.p.white, if self.p.light { 0.8 } else { 0.09 })
    }
}

/// A place on the board: x, y, width, height.
pub(super) type Place = (f32, f32, f32, f32);

/// A card: its shadow, its face lit from above, its edge and the light along its top.
pub(super) fn card(b: &mut Brush, pen: Pen<'_>, (x, y, w, h): Place) {
    let (m, p) = (pen.m, pen.p);
    let k = m.k;
    let r = m.r(x, y, w, h);
    let shadow = Fill::Solid(with_alpha(p.black, p.shade));
    b.rrect_soft(r.translate(vec2(0.0, 2.0 * k)), 7.0 * k, shadow, 5.0 * k);
    let foot = if p.light { 0.04 } else { 0.13 };
    let face = [
        (0.0, mix(p.card, p.white, 0.055)),
        (0.25, p.card),
        (1.0, mix(p.card, p.black, foot)),
    ];
    b.rrect(r, 7.0 * k, Fill::Stops(&face));
    b.rrect_stroke(r, 7.0 * k, k, p.edge);
    let light = with_alpha(p.white, if p.light { 0.9 } else { 0.12 });
    let (x0, x1) = (r.left() + 7.0 * k, r.right() - 7.0 * k);
    b.hline(x0, x1, r.top() + 1.2 * k, k, light);
}

/// A value in its well at `size` points, its unit dim beside it; the whole of it dim where
/// the value is out of use.
pub(super) fn reading(b: &mut Brush, pen: Pen<'_>, r: Rect, st: Look, value: &str, size: f32) {
    let (m, p) = (pen.m, pen.p);
    let k = m.k;
    let edge = if (st.hovered || st.active) && !st.disabled {
        p.acc
    } else {
        p.well_edge
    };
    parts::well(b, r, p.well, edge, pen.lip(), k);
    let ink = Readout {
        value: if st.disabled { p.dim } else { p.ink },
        unit: p.dim,
        size,
        unit_size: 11.0,
    };
    parts::reading(b, pen.s, m, r, value, &ink);
}

/// What a key says: a word, or a sign with the name it is read by.
#[derive(Copy, Clone)]
pub(super) enum Mark {
    /// The same in every language: a note value.
    Str(&'static str),
    Key(&'static str),
    Sign(Sign, &'static str),
}

/// A sign drawn round its key's middle.
pub(super) type Sign = fn(&mut Brush, Pos2, Color32, f32);

/// One key of several, in one rail.
pub(super) struct Keys<'a> {
    pub id: &'static str,
    pub at: Place,
    /// Each key's width: they fill the rail.
    pub widths: &'a [f32],
    pub marks: &'a [Mark],
    /// The key that is lit, if any.
    pub on: Option<usize>,
    pub size: f32,
    /// On the glass: the display's inks, the same in every room.
    pub glass: bool,
}

/// The keys `q`, drawn and pressed; where each stands goes to `hits`. The key pressed, and
/// every key's response.
pub(super) fn keys(
    ui: &mut egui::Ui,
    pen: Pen<'_>,
    q: &Keys<'_>,
    hits: &mut [Rect],
) -> (Option<usize>, Vec<egui::Response>) {
    let (m, p) = (pen.m, pen.p);
    let k = m.k;
    let (x, y, w, h) = q.at;
    let (rail, edge, lip) = if q.glass {
        (p.rail, p.rail_edge, with_alpha(p.white, 0.09))
    } else {
        (p.ground, p.well_edge, pen.lip())
    };
    with_brush(ui.painter(), |b| {
        let r = m.r(x, y, w, h);
        b.rrect(r, 4.5 * k, Fill::Solid(rail));
        b.rrect_stroke(r, 4.5 * k, k, edge);
        let (x0, x1) = (r.left() + 5.0 * k, r.right() - 5.0 * k);
        b.hline(x0, x1, r.bottom() + 0.6 * k, k, lip);
    });
    let mut picked = None;
    let mut resps = Vec::with_capacity(q.marks.len());
    let mut left = x;
    for (i, (mark, wide)) in q.marks.iter().zip(q.widths).enumerate() {
        let r = m.r(left, y, *wide, h);
        if let Some(hit) = hits.get_mut(i) {
            *hit = r;
        }
        let on = q.on == Some(i);
        let resp = ui.interact(r, ui.id().with((q.id, i)), Sense::click());
        let name = match mark {
            Mark::Key(key) => frame::tr(key),
            Mark::Str(word) | Mark::Sign(_, word) => *word,
        };
        resp.widget_info(|| {
            egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, on, name)
        });
        let st = Look::of(&resp, false).lit(on);
        // A hair between two dark keys; a lit one has its own edges.
        let hair = i > 0 && !on && q.on != Some(i - 1);
        with_brush(ui.painter(), |b| {
            if hair {
                let ink = if p.light && !q.glass {
                    p.black
                } else {
                    p.white
                };
                let (y0, y1) = (r.top() + 6.0 * k, r.bottom() - 6.0 * k);
                b.vline(r.left(), y0, y1, k, with_alpha(ink, 0.10));
            }
            key(b, pen, q, r, mark, st);
        });
        if resp.clicked() {
            picked = Some(i);
        }
        resps.push(resp);
        left += wide;
    }
    (picked, resps)
}

/// One key of the rail at `r`.
fn key(b: &mut Brush, pen: Pen<'_>, q: &Keys<'_>, r: Rect, mark: &Mark, st: Look) {
    let (m, p) = (pen.m, pen.p);
    let k = m.k;
    let (ink, lit_ink, light) = if q.glass {
        (p.g_label, p.disc_ink, p.pink)
    } else {
        (p.label, p.on_ink, p.acc)
    };
    let cap = r.shrink(2.0 * k);
    if st.lit {
        if p.glow > 0.05 {
            let bloom = Fill::Solid(with_alpha(light, 0.14 * p.glow));
            b.rrect_soft(cap.expand(2.0 * k), 5.0 * k, bloom, 6.0 * k);
        }
        let up = if p.light && !q.glass { 0.05 } else { 0.16 };
        let face = Fill::V(mix(light, p.white, up), mix(light, p.black, 0.08));
        b.rrect(cap, 3.0 * k, face);
        let (x0, x1) = (r.left() + 5.0 * k, r.right() - 5.0 * k);
        b.hline(x0, x1, r.top() + 3.2 * k, k, with_alpha(p.white, 0.45));
    } else if st.hovered {
        b.rrect(cap, 3.0 * k, Fill::Solid(with_alpha(ink, 0.10)));
    }
    let color = if st.lit { lit_ink } else { ink };
    let word = match mark {
        Mark::Sign(sign, _) => {
            sign(b, r.center(), color, k);
            None
        }
        Mark::Str(word) => Some(Src::Str(word)),
        Mark::Key(key) => Some(Src::Key(key)),
    };
    if let Some(word) = word {
        let weight = if st.lit {
            Weight::SemiBold
        } else {
            Weight::Medium
        };
        let words = Words::new(q.size, color).weight(weight);
        words.put_in(b, pen.s, m.tk, r, egui::Align::Center, word);
    }
    if st.focused {
        focus_ring(b, r, 3.0 * k, pen.s);
    }
}

/// The disc of the chosen point, its number inside: the same on the glass and in the strip.
pub(super) fn disc(b: &mut Brush, pen: Pen<'_>, c: Pos2, place: usize, edge: Color32) {
    const PLACES: [&str; 16] = [
        "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16",
    ];
    let k = pen.m.k;
    b.circle(c, 9.0 * k, Fill::Solid(pen.p.white));
    b.circle_stroke(c, 9.0 * k, 2.2 * k, edge);
    let number = PLACES[place.clamp(1, 16) - 1];
    let words = Words::new(11.0, pen.p.disc_ink).strong();
    let r = Rect::from_center_size(c, vec2(18.0, 18.0) * k);
    words.put_in(b, pen.s, pen.m.tk, r, egui::Align::Center, Src::Str(number));
}

/// A name in capitals on the board, `w` wide at most; where it went.
#[allow(clippy::too_many_arguments)]
pub(super) fn cap(
    b: &mut Brush,
    pen: Pen<'_>,
    at: (f32, f32),
    w: f32,
    align: Align2,
    (size, track): (f32, f32),
    ink: Color32,
    key: &'static str,
) -> Rect {
    parts::caps(size, ink, track).put(b, pen.s, pen.m, at, w, align, Src::Key(key))
}

/// How wide a name in capitals reads, in board points.
pub(super) fn cap_width(
    b: &Brush,
    pen: Pen<'_>,
    (size, track): (f32, f32),
    key: &'static str,
) -> f32 {
    let words = parts::caps(size, pen.p.label, track);
    parts::width(b, pen.s, pen.m, &words, Src::Str(frame::tr(key)))
}

/// A line of light under the glass or a strip at `r` (screen), `inset` points in.
pub(super) fn under(b: &mut Brush, r: Rect, inset: f32, down: f32, light: Color32, k: f32) {
    let (x0, x1) = (r.left() + inset * k, r.right() - inset * k);
    b.hline(x0, x1, r.bottom() + down * k, k, light);
}

/// The board's x of a screen x.
pub(super) fn board_x(m: &Map, x: f32) -> f32 {
    (x - m.p(0.0, 0.0).x) / m.k
}

/// A small triangle from the middle of its base to its tip, `half` its base each side (screen).
pub(super) fn arrow(b: &mut Brush, tip: Pos2, base: Pos2, half: f32, ink: Color32) {
    let along = (tip - base).normalized();
    let side = vec2(-along.y, along.x) * half;
    b.polygon(&[base - side, base + side, tip], ink);
}

/// `line` (places over a cycle, levels) on the screen, over both cycles; a point where the
/// last one stands is left out (a stroke has no direction there).
pub(super) fn over_two(line: &[[f32; 2]], plot: Plot, out: &mut Vec<Pos2>) {
    out.clear();
    for cycle in [0.0f32, 1.0] {
        for q in line {
            let at = pos2(plot.x(q[0] + cycle), plot.y(q[1]));
            if out.last().is_none_or(|last| last.distance(at) > 0.01) {
                out.push(at);
            }
        }
    }
}
