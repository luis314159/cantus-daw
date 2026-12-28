//! What round 51's polished boards share over [`super::board`] (`docs/round51/polish/`):
//! words measured and set as the board sets them (a number and its unit centred as one), the
//! lit key, the «Δ Listen to difference» key in one line, turned metal, a line's bloom in
//! the dark room, lines that end where they leave their plot, and whether a unit's readings
//! still arrive. The inks are the caller's: nothing here names a colour.

use super::board::{self as bd, Map, Readout, Words};
use super::controls;
use super::host::FxHost;
use crate::kit::board as part;
use crate::kit::color::{mix, with_alpha};
use crate::kit::hint::{self, Caps};
use crate::kit::skin::Weight;
use crate::kit::text::{self as ktext, Elide, Face, Policy, Src, Text};
use crate::kit::{focus_ring, with_brush, Brush, Fill, State, Style};
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect, Sense, Vec2};

// ---- words -----------------------------------------------------------------------------

/// How wide `src` reads in `words`, in board points.
pub fn width(b: &Brush, s: &Style, m: &Map, words: &Words, src: Src<'_>) -> f32 {
    let grow = words.size / words.role.size();
    let k = m.tk * s.t.text_scale * grow;
    let extra = (words.spacing / words.size - words.role.tracking() / words.role.size()) * 1000.0;
    let face = Face {
        letters: words.face,
        tracking_milli: extra.round() as i16,
        mono: words.mono,
    };
    let t = Text {
        src,
        role: words.role,
        caps: words.caps,
        align: Align2::LEFT_CENTER,
        policy: Policy::Elide(Elide::End),
        color: words.color,
    };
    ktext::measure_face(b.ctx(), &t, k, face).x / m.k
}

/// The board's sans at `size` in capitals, semi-bold, `track` of the size apart.
pub fn caps(size: f32, color: Color32, track: f32) -> Words {
    Words::new(size, color).strong().caps(size * track)
}

/// A reading in its `well` (screen): the number and its unit three points after it, centred
/// as one, as the board sets every well.
pub fn reading(b: &mut Brush, s: &Style, m: &Map, well: Rect, text: &str, ink: &Readout) {
    let (num, unit) = bd::split(text);
    let value = Words::new(ink.size, ink.value).mono_strong();
    if unit.is_empty() {
        value.put_in(b, s, m.tk, well, egui::Align::Center, Src::Str(num));
        return;
    }
    let small = Words::new(ink.unit_size, ink.unit).weight(Weight::Medium);
    let nw = width(b, s, m, &value, Src::Str(num)) * m.k;
    let uw = width(b, s, m, &small, Src::Str(unit)) * m.k;
    let gap = 3.0 * m.k;
    let x = well.center().x - (nw + gap + uw) * 0.5;
    // A hair of room on each side of a word measured to the pixel, so none is cut.
    let at = |x: f32, w: f32| {
        Rect::from_min_max(pos2(x, well.top()), pos2(x + w + 4.0 * m.k, well.bottom()))
    };
    value.put_in(b, s, m.tk, at(x, nw), egui::Align::Min, Src::Str(num));
    // The unit on the number's baseline: a smaller word centred down the well sits higher.
    let down = (ink.size - ink.unit_size) * 0.36 * m.k;
    let r = at(x + nw + gap, uw).translate(vec2(0.0, down));
    small.put_in(b, s, m.tk, r, egui::Align::Min, Src::Str(unit));
}

/// A level as these boards write it: "+4.0 dB", "0.0 dB", "−0.5 dB".
pub fn db_readout(v: f32, b: &mut String) {
    use std::fmt::Write as _;
    let _ = if v.abs() < 0.05 {
        write!(b, "0.0 dB")
    } else if v < 0.0 {
        write!(b, "\u{2212}{:.1} dB", -v)
    } else {
        write!(b, "+{v:.1} dB")
    };
}

// ---- light and metal ---------------------------------------------------------------------

/// A ramp of three stops at `t` (0 … 1).
fn ramp(stops: [Color32; 3], t: f32) -> Color32 {
    if t < 0.5 {
        mix(stops[0], stops[1], t * 2.0)
    } else {
        mix(stops[1], stops[2], t * 2.0 - 1.0)
    }
}

/// A well a value reads in: its ground, its edge, and the light on the lip under it.
pub fn well(b: &mut Brush, r: Rect, ground: Color32, edge: Color32, lip: Color32, k: f32) {
    b.rrect(r, 3.5 * k, Fill::Solid(ground));
    b.rrect_stroke(r, 3.5 * k, k, edge);
    let y = r.bottom() + 0.6 * k;
    b.hline(r.left() + 4.0 * k, r.right() - 4.0 * k, y, k, lip);
}

/// The circle at `r` drawn in a ramp of three stops from its top to its foot: the light round
/// a turned edge.
pub fn rim(b: &mut Brush, c: Pos2, r: f32, w: f32, stops: [Color32; 3]) {
    const N: usize = 24;
    let step = std::f32::consts::TAU / N as f32;
    for i in 0..N {
        let a = i as f32 * step;
        let t = 0.5 + 0.5 * cantus_dsp::math::sin(a + 0.5 * step);
        b.arc(c, r, a, a + step, w, ramp(stops, t), false);
    }
}

/// The glints of a spun face of radius `r`: for each direction a few fans of `light`, each
/// (half-width in radians, alpha), narrow ones over wide ones.
pub fn glints(b: &mut Brush, c: Pos2, r: f32, at: &[f32], fans: &[(f32, f32)], light: Color32) {
    for a0 in at {
        for (half, alpha) in fans {
            const N: usize = 8;
            let ink = with_alpha(light, *alpha);
            let mut last = part::at(c, r, a0 - half);
            for i in 1..=N {
                let next = part::at(c, r, a0 - half + 2.0 * half * i as f32 / N as f32);
                b.shaded_tri([c, last, next], [ink; 3]);
                last = next;
            }
        }
    }
}

/// A convex shape under a ramp of three stops from `from` to `to` (screen), its edge the
/// caller's stroke.
pub fn ramp_shape(b: &mut Brush, pts: &[Pos2], from: Pos2, to: Pos2, stops: [Color32; 3]) {
    if pts.len() < 3 {
        return;
    }
    let along = to - from;
    let l2 = along.length_sq().max(1e-6);
    let ink = |p: Pos2| ramp(stops, (p - from).dot(along) / l2);
    let mid = pts.iter().fold(Vec2::ZERO, |a, p| a + p.to_vec2()) / pts.len() as f32;
    let c = mid.to_pos2();
    let mut last = pts[pts.len() - 1];
    for p in pts {
        b.shaded_tri([c, last, *p], [ink(c), ink(last), ink(*p)]);
        last = *p;
    }
}

/// A closed outline of a few points.
pub fn outline(b: &mut Brush, pts: &[Pos2], w: f32, color: Color32) {
    for i in 0..pts.len() {
        b.segment(pts[i], pts[(i + 1) % pts.len()], w, color, false);
    }
}

/// Night's bloom under a line: nothing in the other rooms (`glow` 0).
pub fn bloom_line(b: &mut Brush, pts: &[Pos2], w: f32, color: Color32, glow: f32, k: f32) {
    if glow < 0.05 {
        return;
    }
    let light = with_alpha(color, 0.12 * glow);
    b.glow_polyline(pts, w * k, light, light, 2.4 * glow * k);
}

/// Night's bloom under an arc.
#[allow(clippy::too_many_arguments)]
pub fn bloom_arc(
    b: &mut Brush,
    c: Pos2,
    r: f32,
    a0: f32,
    a1: f32,
    color: Color32,
    glow: f32,
    k: f32,
) {
    if glow < 0.05 {
        return;
    }
    for (w, a) in [(9.0, 0.05), (6.0, 0.08)] {
        b.arc(c, r, a0, a1, w * k, with_alpha(color, a * glow), true);
    }
}

/// The runs of `ok` points as index ranges, each stretched to the point before and after it:
/// a line drawn over them ends at its plot's edge (where the caller holds the points that
/// left it) instead of running along it.
pub fn runs(n: usize, ok: impl Fn(usize) -> bool, mut draw: impl FnMut(std::ops::Range<usize>)) {
    let mut from = None;
    for i in 0..=n {
        let on = i < n && ok(i);
        match (on, from) {
            (true, None) => from = Some(i),
            (false, Some(a)) => {
                draw(usize::saturating_sub(a, 1)..(i + 1).min(n));
                from = None;
            }
            _ => {}
        }
    }
}

// ---- keys --------------------------------------------------------------------------------

/// The paint of a key: dark, and lit in its unit's light.
#[derive(Copy, Clone, Debug)]
pub struct LampInk {
    /// The dark key's face, top and foot, its edge and its word.
    pub off: [Color32; 2],
    pub edge: Color32,
    pub ink: Color32,
    /// The lit key's colour and how far its foot falls to black, and its word.
    pub lit: Color32,
    pub fall: f32,
    pub lit_ink: Color32,
    /// The light along the dark key's top.
    pub lip: f32,
    /// Night's bloom round the lit key.
    pub glow: f32,
    pub white: Color32,
    pub black: Color32,
}

/// A key at `r` (screen) with its word centred at `size` points, after `sign` when it has
/// one; lit, dark, under the hand or focused as `st` says.
#[allow(clippy::too_many_arguments)]
pub fn lamp(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    r: Rect,
    ink: &LampInk,
    (word, size): (Src<'_>, f32),
    sign: Option<&str>,
    st: State,
) {
    let k = m.k;
    let radius = 4.0 * k;
    let shadow = with_alpha(ink.black, 0.35);
    b.rrect(r.translate(vec2(0.0, 1.5 * k)), radius, Fill::Solid(shadow));
    if st.lit && ink.glow > 0.05 {
        let light = with_alpha(ink.lit, 0.16 * ink.glow);
        b.rrect_soft(r.expand(3.0 * k), 7.0 * k, Fill::Solid(light), 9.0 * k);
    }
    let up = if st.hovered || st.active { 0.08 } else { 0.0 };
    let [top, foot] = if st.lit {
        [
            mix(ink.lit, ink.white, 0.22),
            mix(ink.lit, ink.black, ink.fall),
        ]
    } else {
        ink.off
    };
    let face = Fill::V(mix(top, ink.white, up), mix(foot, ink.white, up));
    b.rrect(r, radius, face);
    b.rrect_stroke(r, radius, k, if st.lit { ink.black } else { ink.edge });
    let lip = with_alpha(ink.white, if st.lit { 0.5 } else { ink.lip });
    let y = r.top() + 1.3 * k;
    b.hline(r.left() + radius, r.right() - radius, y, k, lip);
    let color = if st.lit { ink.lit_ink } else { ink.ink };
    let words = Words::new(size, color).strong();
    match sign {
        None => {
            words.put_in(b, s, m.tk, r, egui::Align::Center, word);
        }
        Some(sign) => {
            let mark = Words::new(15.0, color).strong();
            let sw = (width(b, s, m, &mark, Src::Str(sign)) + 7.0) * k;
            let ww = width(b, s, m, &words, word) * k;
            let x = r.center().x - (sw + ww) * 0.5;
            let at = |x: f32, w: f32| {
                Rect::from_min_max(pos2(x, r.top()), pos2(x + w + 4.0 * k, r.bottom()))
            };
            mark.put_in(b, s, m.tk, at(x, sw), egui::Align::Min, Src::Str(sign));
            words.put_in(b, s, m.tk, at(x + sw, ww), egui::Align::Min, word);
        }
    }
    if st.focused {
        focus_ring(b, r, radius, s);
    }
}

/// The «Δ Listen to difference» key (ADR 0195) in one line, at `r` (board), `size` points: a
/// click turns the unit's `delta` on and off, one undo step each; right-click learns it; the
/// hint says what it does. Its rect on screen.
#[allow(clippy::too_many_arguments)]
pub fn delta_lamp(
    ui: &mut egui::Ui,
    s: &Style,
    host: &mut dyn FxHost,
    m: &Map,
    r: (f32, f32, f32, f32),
    ink: &LampInk,
    size: f32,
    tip: &'static str,
) -> Rect {
    let rect = m.r(r.0, r.1, r.2, r.3);
    let spec = host.spec();
    let on = spec.get("delta") >= 0.5;
    let Some(info) = spec.param("delta") else {
        return rect;
    };
    let name = super::frame::tr(info.label_key);
    let resp = ui.interact(rect, ui.id().with("fx-delta-key"), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, on, name));
    let st = State::of(&resp, false).lit(on);
    with_brush(ui.painter(), |b| {
        let word = (Src::Key(info.label_key), size);
        lamp(b, s, m, rect, ink, word, Some("\u{394}"), st);
    });
    let learnt = controls::stepped_offer(ui, s, host, "delta", name, &resp);
    if resp.clicked() && !learnt {
        host.set("delta", if on { 0.0 } else { 1.0 }, None);
    }
    if resp.hovered() {
        hint::set_text(ui.ctx(), name, super::frame::tr(tip), Caps::NONE);
    }
    rect
}

/// The tag that says Δ is heard (ADR 0195): its foot 5 points under the baseline `y`, its
/// right end at `right` (board), as wide as its words.
#[allow(clippy::too_many_arguments)]
pub fn delta_tag(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    (right, y): (f32, f32),
    ground: Color32,
    edge: Color32,
    ink: Color32,
    key: &'static str,
) {
    let words = Words::new(11.0, ink).strong();
    let w = width(b, s, m, &words, Src::Key(key)) + 14.0;
    let r = m.r(right - w, y - 13.0, w, 18.0);
    b.rrect(r, 3.0 * m.k, Fill::Solid(ground));
    b.rrect_stroke(r, 3.0 * m.k, m.k, edge);
    let at = (right - w + 7.0, y);
    words.put(b, s, m, at, w, Align2::LEFT_CENTER, Src::Key(key));
}

// ---- the readings ------------------------------------------------------------------------

/// Whether a unit's readings still arrive, by a count that moves with every block it plays.
#[derive(Copy, Clone, Debug, Default)]
pub struct Pulse {
    last: Option<f32>,
    /// When the count last moved, and the frames drawn since.
    at: f64,
    frames: u32,
}

/// A count this old (s) and this many frames unmoved is of a unit that is not playing. The
/// frames keep a slow screen (and a still taken a quarter second a frame) from reading one
/// late frame as silence.
pub const STALE_S: f64 = 0.25;
pub const STALE_FRAMES: u32 = 16;

impl Pulse {
    /// Note the count at `now` (s), `None` when the unit has told nothing yet (a count may
    /// pass through 0 as it wraps): true while the readings are of now.
    pub fn beat(&mut self, count: Option<f32>, now: f64) -> bool {
        let Some(count) = count else {
            *self = Pulse::default();
            return false;
        };
        if self.last != Some(count) || now < self.at {
            *self = Pulse {
                last: Some(count),
                at: now,
                frames: 0,
            };
        } else {
            self.frames = self.frames.saturating_add(1);
        }
        self.frames < STALE_FRAMES || now - self.at <= STALE_S
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_ends_where_it_leaves_its_plot() {
        let ok = [false, true, true, false, false, false, true];
        let mut seen = Vec::new();
        runs(ok.len(), |i| ok[i], |r| seen.push(r));
        assert_eq!(seen, [0..4, 5..7]);
        seen.clear();
        runs(3, |_| false, |r| seen.push(r));
        assert!(seen.is_empty(), "nothing of it is on the plot");
    }

    #[test]
    fn readings_are_of_now_until_the_count_stands_still() {
        let mut p = Pulse::default();
        assert!(!p.beat(None, 0.0), "never played");
        assert!(p.beat(Some(512.0), 0.0));
        // Sixty frames a second: a quarter of a second after the last block, no longer.
        let mut t = 0.0;
        while p.beat(Some(512.0), t) {
            t += 1.0 / 60.0;
            assert!(t < 1.0, "never rests");
        }
        assert!(t > STALE_S, "{t}");
        assert!(
            p.beat(Some(0.0), t),
            "a new block wakes it, the count wrapped to 0"
        );
    }

    #[test]
    fn a_level_is_written_with_a_true_minus() {
        let say = |v: f32| {
            let mut b = String::new();
            db_readout(v, &mut b);
            b
        };
        assert_eq!(say(4.0), "+4.0 dB");
        assert_eq!(say(0.01), "0.0 dB");
        assert_eq!(say(-0.5), "\u{2212}0.5 dB");
    }
}
