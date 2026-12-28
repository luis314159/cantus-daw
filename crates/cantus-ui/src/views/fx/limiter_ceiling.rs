//! Terminus as **the ceiling** (round 51, ADR 0190's way; the approved board
//! `docs/round51/faces5/terminus-A.png`, «El techo», with its Paper and Night rooms; its code
//! `tools/design/r51faces5/terminus.py`).
//!
//! The ceiling is the horizon of the picture and the signal crosses it: the song enters at
//! Gain (left, with the DC filter that acts before it), meets the red line in the glass, and
//! the line lands in the Ceiling ring (right, with true peak) — two equal heroes. In the glass
//! (`limiter_glass.rs`) the output under the line and, over it hatched red, exactly what the
//! limiter takes, with what the clipper takes first in amber at each peak's top; under it, on
//! its own LUFS scale, the short-term loudness along the song with the target dotted; the
//! selection shaded through both and each bar's deepest cut printed (a click goes there); the
//! reduction now and the output peaks beside it. Under them the delivery
//! (`limiter_delivery.rs`): a loudness ruler (the platform's target a lit mark, the over in
//! red up to the integrated, short-term and momentary as pointers), the verdict, the
//! platform, the target and one table (now, highest, the song, the selection). On the deck
//! Style with its engine's words in one line, the output, and seven rings with their names
//! and values beside them.
//!
//! Its skin is the unit's (ADR 0074's sheet, `kit/skin/dynamics.rs` TERMINUS): flat graphite
//! with a red cast, the ceiling a red line, the music behind dark glass, value rings without
//! bodies, pills, mono readouts, a stripe. Every ink is the board's
//! (`skin::boards_terminus`'s three rooms).
//!
//! Everything it shows is the unit's: the parameters, the telemetry's columns (the input
//! after the gain, the output true peak, the reduction, the clipper's work, the loudness
//! energy) and meters, and the loudness the editor measures from them. It moves only while
//! sound comes through; silent, it holds and asks for no frame (ADR 0106).

use super::super::board::{self as bd, Map, Words};
use super::super::controls;
use super::super::frame;
use super::super::host::FxHost;
use super::{Col, State};
use crate::kit::board as part;
use crate::kit::brush::Baked;
use crate::kit::cell::CellLook;
use crate::kit::color::{mix, with_alpha};
use crate::kit::hint::{self, Caps};
use crate::kit::skin::boards::{TerminusInk, TerminusPal, TERMINUS_ROOMS};
use crate::kit::skin::Weight;
use crate::kit::text::Src;
use crate::kit::{with_brush, Brush, Fill, State as KitState, Style};
use cantus_dsp::terminus::LimSettings;
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect, Sense};
use std::collections::VecDeque;
use std::fmt::Write as _;

/// Where the ceiling's line crosses the glass, and the heroes' rings stand (board y): the
/// glass's dB scale keeps the ceiling 8.5 dB under its top.
pub const LY: f32 = 44.0 + 38.0 + 122.0 * 8.5 / 21.0;
/// Silent columns the live picture keeps taking after the sound stops (three seconds: the
/// loudness falls to rest); past them it holds (ADR 0106).
pub const TAIL: usize = 300;
/// How long the face may wait for the next column before it rests.
const STALE_S: f64 = 0.25;

/// What is being dragged on the displays.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Grab {
    /// The ceiling's line or its grip on the glass.
    Ceiling,
    /// The target's dotted line in the loudness lane.
    Target,
    /// The target's mark on the delivery ruler.
    Ruler,
    /// The song view, moved along.
    Pan,
}

/// Where each control was drawn last frame (tests point at them).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Hits {
    pub gain: Rect,
    pub ceiling: Rect,
    pub dc: Rect,
    pub tp: Rect,
    /// The glass's plot (the music and the loudness lane), the ceiling's grip, the target's
    /// line in the lane (its y), the bar row.
    pub plot: Rect,
    pub grip: Rect,
    pub target_y: f32,
    pub views: [Rect; 2],
    pub follow: Rect,
    pub whole: Rect,
    pub forget: Rect,
    pub spans: [Rect; 3],
    pub freeze: Rect,
    pub meters: Rect,
    pub ruler: Rect,
    /// The target's mark on the ruler (its x).
    pub ruler_x: f32,
    pub profile: Rect,
    pub target: Rect,
    pub reset: Rect,
    pub pause: Rect,
    pub on_play: Rect,
    pub style: [Rect; 5],
    pub delta: Rect,
    pub monitor: [Rect; 3],
    pub trigger: Rect,
    pub dither: Rect,
    pub shape: Rect,
    /// Lookahead, attack, release, knee, clipper, link transients, link release.
    pub rings: [Rect; 7],
}

impl Default for Hits {
    fn default() -> Self {
        let n = Rect::NOTHING;
        Hits {
            gain: n,
            ceiling: n,
            dc: n,
            tp: n,
            plot: n,
            grip: n,
            target_y: 0.0,
            views: [n; 2],
            follow: n,
            whole: n,
            forget: n,
            spans: [n; 3],
            freeze: n,
            meters: n,
            ruler: n,
            ruler_x: 0.0,
            profile: n,
            target: n,
            reset: n,
            pause: n,
            on_play: n,
            style: [n; 5],
            delta: n,
            monitor: [n; 3],
            trigger: n,
            dither: n,
            shape: n,
            rings: [n; 7],
        }
    }
}

/// The rings' parameters, in the deck's order.
pub const RINGS: [&str; 7] = ["look", "att", "rel", "knee", "clip", "link_t", "link_r"];

/// What the face shows now (tests read it).
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct Now {
    /// The pixel runs the glass drew, and the newest column the live picture takes.
    pub strips: usize,
    pub end: Option<u64>,
    /// The cut figures printed under the glass, the deepest of them, and the newest drawn
    /// column's reduction.
    pub cuts: usize,
    pub deepest: f32,
    /// Sound has come since the editor opened.
    pub heard: bool,
    /// The deepest reduction and the highest true peak the meters print.
    pub held_gr: f32,
    pub held_tp: f32,
}

/// What the face remembers between frames.
#[derive(Debug, Default)]
pub struct Face {
    pub hits: Hits,
    pub now: Now,
    /// The history's column count when last taken, and the silent columns since sound.
    cols: u64,
    quiet: usize,
    /// When a column the glass draws last came, and whether the transport plays.
    moved_at: Option<f64>,
    playing: bool,
    /// The meters as they stood last frame (they fall on their own after the sound).
    meters: [f32; 6],
    pub(super) drag: Option<Grab>,
    /// Where a drag started: the pointer's y (screen) and the value it moves.
    pub(super) drag_from: (f32, f32),
    /// The grounds as drawn (case, panels, glasses), and what they were drawn for.
    baked: Baked,
    baked_for: Option<(Rect, TerminusInk)>,
    /// Each cut figure under the glass and where in the song it points.
    pub cuts: Vec<(Rect, Option<i64>)>,
    /// The bar lines in view: (0-based bar, tick).
    pub(super) bars: Vec<(i64, f64)>,
    /// The cut's tops along the glass (x0, x1, top y), for its hatching.
    pub(super) tops: Vec<(f32, f32, f32)>,
    /// The style's one-line words: per style, language and scale.
    pub(super) style_words: Option<((usize, crate::i18n::Locale, u32), String)>,
    /// «Dither: Off», «Noise shaping: Flat»: per dither, shape and language.
    pub(super) fields: Option<((usize, usize, crate::i18n::Locale), String, String)>,
    /// The profile's rule and where its lines break: per profile, language, scale.
    pub(super) rule: Option<Rule>,
    /// The verdict's split onto a second line: per its words and the scale.
    pub(super) verdict_split: Option<((u64, u32), usize)>,
}

/// The profile's rule, cached: (its key — profile, language, scale), its words, where its
/// lines break.
pub(super) type Rule = (
    (Option<usize>, crate::i18n::Locale, u32),
    String,
    [usize; 2],
);

/// Whether a column carries sound (or the limiter still moves it).
pub fn sounds(c: &Col) -> bool {
    c.input_db > -96.0 || c.output_db > -96.0 || c.gr_db > 0.01
}

impl Face {
    /// Sound came through lately, the transport plays, a meter still falls, something is
    /// dragged: frames wanted.
    pub fn live(&self) -> bool {
        self.moved_at.is_some() || self.playing || self.drag.is_some()
    }

    /// Take the columns the history gained since last frame, at `now` (seconds): the live
    /// picture follows them while sound comes and for the tail after it; past the tail it
    /// holds. The meters moving keep frames coming too.
    pub(super) fn take(
        &mut self,
        live: &VecDeque<Col>,
        total: u64,
        meters: [f32; 6],
        playing: bool,
        now: f64,
    ) {
        if total < self.cols {
            self.cols = 0;
            self.quiet = 0;
            self.now.end = None;
        }
        let new = (total - self.cols).min(live.len() as u64) as usize;
        self.cols = total;
        let mut drawn = false;
        for (i, c) in live.iter().skip(live.len() - new).enumerate() {
            if sounds(c) {
                self.quiet = 0;
                self.now.heard = true;
            } else {
                self.quiet += 1;
            }
            if self.quiet <= TAIL && self.now.heard {
                self.now.end = Some(total - new as u64 + i as u64 + 1);
                drawn = true;
            }
        }
        if meters != self.meters {
            self.meters = meters;
            drawn = true;
        }
        self.playing = playing;
        if drawn {
            self.moved_at = Some(now);
        } else if self.moved_at.is_some_and(|w| now - w > STALE_S || now < w) {
            self.moved_at = None;
        }
    }
}

// ---- inks ------------------------------------------------------------------------------

/// The room's paint for the face now (the theme as installed: the style a unit's frame
/// hands its body carries the skin's own ground).
pub(super) fn ink() -> TerminusInk {
    TerminusPal::pick(&TERMINUS_ROOMS, &crate::kit::tokens::current())
}

/// How strong Night's bloom is in `p`'s room: none in Slate and Paper, whole in Night.
pub(super) fn bloom(p: &TerminusInk) -> f32 {
    (p.glow / 2.2).clamp(0.0, 1.0)
}

/// A chosen pill's face: the bank's own tone tinted by the accent.
pub(super) fn lit(p: &TerminusInk) -> Color32 {
    mix(p.pill, p.acc, if p.light { 0.10 } else { 0.24 })
}

// ---- words -----------------------------------------------------------------------------

/// Words in the board's sans at `size`, `weight`.
pub(super) fn sans(size: f32, color: Color32, weight: Weight) -> Words {
    Words::new(size, color).weight(weight)
}

/// The boards' mono at 500.
pub(super) fn mono(size: f32, color: Color32) -> Words {
    Words::new(size, color).mono_strong()
}

/// How wide `src` reads in `words`, board points.
pub(super) fn text_w(b: &Brush, s: &Style, m: &Map, words: &Words, src: Src<'_>) -> f32 {
    use crate::kit::text::{self as ktext, Elide, Face as TFace, Policy, Text};
    let grow = words.size / words.role.size();
    let k = m.tk * s.t.text_scale * grow;
    let extra = (words.spacing / words.size - words.role.tracking() / words.role.size()) * 1000.0;
    let face = TFace {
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

/// Words placed on their baseline at board `(x, y)` by `align`, as wide as they read (no
/// box to elide in). Returns their width, board points.
#[allow(clippy::too_many_arguments)]
pub(super) fn put(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    words: &Words,
    (x, y): (f32, f32),
    align: egui::Align,
    src: Src<'_>,
) -> f32 {
    let w = text_w(b, s, m, words, src);
    let x0 = match align {
        egui::Align::Min => x,
        egui::Align::Center => x - w * 0.5,
        egui::Align::Max => x - w,
    };
    words.put(b, s, m, (x0, y), w + 2.0, Align2::LEFT_CENTER, src);
    w
}

/// A value and its unit set apart on the baseline `y`: the number in the mono at `size`,
/// the unit at 11 in `dim`, 4 points after it; the pair placed at `x` by `align`.
#[allow(clippy::too_many_arguments)]
pub(super) fn value(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    (x, y): (f32, f32),
    align: egui::Align,
    text: &str,
    size: f32,
    ink: Color32,
    dim: Color32,
) {
    let (num, unit) = bd::split(text);
    let nw = mono(size, ink);
    let uw = sans(11.0, dim, Weight::Regular);
    let vw = text_w(b, s, m, &nw, Src::Str(num));
    let w_u = if unit.is_empty() {
        0.0
    } else {
        text_w(b, s, m, &uw, Src::Str(unit)) + 4.0
    };
    let x0 = match align {
        egui::Align::Min => x,
        egui::Align::Center => x - (vw + w_u) * 0.5,
        egui::Align::Max => x - vw - w_u,
    };
    nw.put(
        b,
        s,
        m,
        (x0, y),
        vw + 2.0,
        Align2::LEFT_CENTER,
        Src::Str(num),
    );
    if !unit.is_empty() {
        uw.put(
            b,
            s,
            m,
            (x0 + vw + 4.0, y),
            w_u + 2.0,
            Align2::LEFT_CENTER,
            Src::Str(unit),
        );
    }
}

/// A number with a true minus, one decimal (a value that rounds to zero has no sign).
pub struct Signed(pub f32);

impl std::fmt::Display for Signed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let v = if self.0.abs() < 0.05 { 0.0 } else { self.0 };
        if v < 0.0 {
            write!(f, "\u{2212}{:.1}", -v)
        } else {
            write!(f, "{v:.1}")
        }
    }
}

/// A reading that may not exist yet: one decimal with a true minus, or a dash.
pub struct Maybe(pub Option<f64>);

impl std::fmt::Display for Maybe {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.0 {
            Some(v) if v.is_finite() && v > -150.0 => write!(f, "{}", Signed(v as f32)),
            _ => f.write_str("\u{2014}"),
        }
    }
}

// ---- painters (the board's parts, each in the face's paint) ----------------------------

/// A panel: its shadow, its plate's light-to-dark face, an edge, a light line on its top.
pub(super) fn panel(b: &mut Brush, m: &Map, p: &TerminusInk, (x, y, w, h): (f32, f32, f32, f32)) {
    let k = m.k;
    b.rrect(
        m.r(x, y + 2.0, w, h),
        7.0 * k,
        Fill::Solid(with_alpha(p.black, p.shade)),
    );
    let r = m.r(x, y, w, h);
    b.rrect(
        r,
        7.0 * k,
        Fill::V(mix(p.plate, p.white, 0.05), mix(p.plate, p.black, 0.08)),
    );
    b.rrect_stroke(r, 7.0 * k, k, p.edge);
    b.hline(
        m.p(x + 7.0, 0.0).x,
        m.p(x + w - 7.0, 0.0).x,
        m.p(0.0, y + 1.0).y,
        0.8 * k,
        with_alpha(p.white, if p.light { 0.7 } else { 0.10 }),
    );
}

/// A dark glass (`Display::Glass`, dark in every room) in its rim.
pub(super) fn glass_ground(
    b: &mut Brush,
    m: &Map,
    p: &TerminusInk,
    (x, y, w, h): (f32, f32, f32, f32),
) {
    let k = m.k;
    b.rrect(
        m.r(x - 2.0, y - 2.0, w + 4.0, h + 4.0),
        7.0 * k,
        Fill::Solid(mix(p.case1, p.black, 0.45)),
    );
    b.rrect(m.r(x, y, w, h), 5.0 * k, Fill::V(p.glass_hi, p.glass));
}

/// A section's name with the unit's stripe (`Plate::Stripe`).
pub(super) fn heading(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &TerminusInk,
    (x, y): (f32, f32),
    src: Src<'_>,
) {
    b.rrect(m.r(x, y - 9.0, 3.0, 11.0), 1.2 * m.k, Fill::Solid(p.stripe));
    put(
        b,
        s,
        m,
        &sans(12.0, p.label, Weight::SemiBold),
        (x + 9.0, y),
        egui::Align::Min,
        src,
    );
}

/// The case: matte graphite with a red cast, and every panel and glass on it — what
/// changes only with the window and the room.
fn case(b: &mut Brush, m: &Map, p: &TerminusInk) {
    b.rect(
        b.snap_rect(m.r(0.0, 38.0, 1000.0, 578.0)),
        Fill::V(p.case0, p.case1),
    );
    panel(b, m, p, (16.0, 44.0, 120.0, 250.0));
    glass_ground(b, m, p, (146.0, 44.0, 582.0, 250.0));
    panel(b, m, p, (738.0, 44.0, 118.0, 250.0));
    glass_ground(b, m, p, (866.0, 44.0, 118.0, 250.0));
    panel(b, m, p, (16.0, 302.0, 968.0, 150.0));
    glass_ground(b, m, p, (28.0, 308.0, 944.0, 54.0));
    panel(b, m, p, (16.0, 460.0, 968.0, 154.0));
}

/// A value ring (`KnobShape::Arc`, no body) at screen `c`, radius `r` board points: the
/// 270° track, the value from its default in the accent, the kit's notch where the default
/// is not an end, a flat disc in the plate's tone with a hairline rim, a pointer.
#[allow(clippy::too_many_arguments)]
pub(super) fn ring(
    b: &mut Brush,
    m: &Map,
    p: &TerminusInk,
    c: Pos2,
    r: f32,
    v: f32,
    from: f32,
    sw: f32,
    hot: bool,
) {
    let k = m.k;
    b.arc(
        c,
        r * k,
        part::ang(0.0),
        part::ang(1.0),
        sw * k,
        p.track,
        true,
    );
    if (v - from).abs() > 1e-3 {
        b.arc(
            c,
            r * k,
            part::ang(v.min(from)),
            part::ang(v.max(from)),
            sw * k,
            p.acc,
            true,
        );
    }
    if from > 0.001 && from < 0.999 {
        let a = part::ang(from);
        b.segment(
            part::at(c, (r + 4.0) * k, a),
            part::at(c, (r + 8.5) * k, a),
            2.4 * k,
            p.ink,
            false,
        );
    }
    let d = r - sw - 3.0;
    b.circle(c, d * k, Fill::Solid(p.disc));
    b.circle_stroke(c, (d - 0.7) * k, 1.4 * k, p.rim);
    let av = part::ang(v);
    b.segment(
        part::at(c, d * 0.32 * k, av),
        part::at(c, d * 0.84 * k, av),
        (d * 0.1).max(2.0) * k,
        p.pointer,
        true,
    );
    if hot {
        b.circle_stroke(c, (r + sw * 0.5 + 1.0) * k, k, with_alpha(p.acc, 0.55));
    }
}

/// A pill (`SwitchShape::Pill`) at board `(x, y, w, h)`: when on, a tinted face, a lit edge
/// and the word at full ink; a `switch` pill carries its knob at its left.
#[allow(clippy::too_many_arguments)]
pub(super) fn pill(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &TerminusInk,
    (x, y, w, h): (f32, f32, f32, f32),
    word: Src<'_>,
    on: bool,
    switch: bool,
    size: f32,
    st: KitState,
) {
    let k = m.k;
    let r = m.r(x, y, w, h);
    let ground = if on { lit(p) } else { p.pill };
    let ground = if st.hovered {
        mix(ground, p.ink, 0.06)
    } else {
        ground
    };
    b.rrect(r, h * 0.5 * k, Fill::Solid(ground));
    if on {
        b.rrect_stroke(r, h * 0.5 * k, 1.4 * k, p.acc);
    } else {
        b.rrect_stroke(r, h * 0.5 * k, 0.8 * k, p.edge);
    }
    let mut cx = x + w * 0.5;
    let mut room = w - 8.0;
    if switch {
        let cy = y + h * 0.5;
        b.rrect(
            m.r(x + 5.0, cy - 5.0, 18.0, 10.0),
            5.0 * k,
            Fill::Solid(if on { p.acc } else { p.well }),
        );
        b.circle(
            m.p(if on { x + 18.0 } else { x + 10.0 }, cy),
            3.6 * k,
            Fill::Solid(if on { p.well } else { p.dim }),
        );
        cx = x + 26.0 + (w - 30.0) * 0.5;
        room = w - 30.0;
    }
    let words = if on {
        sans(size, p.ink, Weight::SemiBold)
    } else {
        sans(size, p.pill_ink, Weight::Regular)
    };
    words.put(
        b,
        s,
        m,
        (cx, y + h * 0.5 + size * 0.36),
        room,
        Align2::CENTER_CENTER,
        word,
    );
    if st.focused {
        crate::kit::focus_ring(b, r, h * 0.5 * k, s);
    }
}

/// A segmented pill at board `(x, y, w, h)`: one choice tinted with its edge lit, rules
/// between the others, the hovered one lifted.
#[allow(clippy::too_many_arguments)]
pub(super) fn seg(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &TerminusInk,
    (x, y, w, h): (f32, f32, f32, f32),
    labels: &[Src<'_>],
    chosen: usize,
    hovered: Option<usize>,
    size: f32,
) {
    let k = m.k;
    let r = m.r(x, y, w, h);
    b.rrect(r, h * 0.5 * k, Fill::Solid(p.pill));
    b.rrect_stroke(r, h * 0.5 * k, 0.8 * k, p.edge);
    let n = labels.len().max(1);
    let cw = w / n as f32;
    for (i, lab) in labels.iter().enumerate() {
        let on = i == chosen;
        let x0 = x + i as f32 * cw;
        let inner = m.r(x0 + 1.5, y + 1.5, cw - 3.0, h - 3.0);
        if on {
            b.rrect(inner, (h - 3.0) * 0.5 * k, Fill::Solid(lit(p)));
            b.rrect_stroke(inner, (h - 3.0) * 0.5 * k, 1.4 * k, p.acc);
        } else {
            if hovered == Some(i) {
                b.rrect(
                    inner,
                    (h - 3.0) * 0.5 * k,
                    Fill::Solid(with_alpha(p.ink, 0.06)),
                );
            }
            if i > 0 && i != chosen + 1 {
                b.vline(
                    m.p(x0, 0.0).x,
                    m.p(0.0, y + 6.0).y,
                    m.p(0.0, y + h - 6.0).y,
                    k,
                    p.rule,
                );
            }
        }
        let words = if on {
            sans(size, p.ink, Weight::SemiBold)
        } else {
            sans(size, p.pill_ink, Weight::Regular)
        };
        words.put(
            b,
            s,
            m,
            (x0 + cw * 0.5, y + h * 0.5 + size * 0.36),
            cw - 4.0,
            Align2::CENTER_CENTER,
            *lab,
        );
    }
}

/// A dashed pill's outline at board `(x, y, w, h)` (a disabled field).
fn dashed_pill(b: &mut Brush, m: &Map, (x, y, w, h): (f32, f32, f32, f32), color: Color32) {
    let k = m.k;
    let rr = h * 0.5;
    let mut pts = [Pos2::ZERO; 42];
    // The top edge left to right, the right end, the bottom right to left, the left end.
    let mut i = 0;
    let mut push = |q: Pos2| {
        if i < pts.len() {
            pts[i] = q;
            i += 1;
        }
    };
    push(m.p(x + rr, y));
    push(m.p(x + w - rr, y));
    for j in 1..=19 {
        let a = -std::f32::consts::FRAC_PI_2 + std::f32::consts::PI * j as f32 / 20.0;
        push(m.p(x + w - rr + rr * a.cos(), y + rr + rr * a.sin()));
    }
    push(m.p(x + rr, y + h));
    for j in 1..=19 {
        let a = std::f32::consts::FRAC_PI_2 + std::f32::consts::PI * j as f32 / 20.0;
        push(m.p(x + rr + rr * a.cos(), y + rr + rr * a.sin()));
    }
    push(m.p(x + rr, y));
    b.dashed(&pts[..i], 0.8 * k, color, 3.0 * k, 3.0 * k);
}

/// A menu field at board `(x, y, w, h)` with `text`: a well, its word, a chevron; disabled
/// (Shaping while Dither is off): no well, a dashed edge, its word and chevron faded.
#[allow(clippy::too_many_arguments)]
pub(super) fn menu(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &TerminusInk,
    (x, y, w, h): (f32, f32, f32, f32),
    text: &str,
    enabled: bool,
    st: KitState,
) {
    let k = m.k;
    let r = m.r(x, y, w, h);
    let rr = h * 0.5 * k;
    if enabled {
        b.rrect(r, rr, Fill::Solid(p.well));
        b.rrect_stroke(r, rr, k, with_alpha(p.well_edge, 0.6));
        b.hline(
            r.left() + rr,
            r.right() - rr,
            r.bottom() - 0.4 * k,
            0.8 * k,
            with_alpha(p.white, 0.10),
        );
        if st.hovered || st.active {
            b.rrect(r, rr, Fill::Solid(with_alpha(p.ink, 0.05)));
        }
    } else {
        dashed_pill(
            b,
            m,
            (x + 0.5, y + 0.5, w - 1.0, h - 1.0),
            with_alpha(p.dim, 0.45),
        );
    }
    // Disabled, the word dims but stays legible (ADR 0175's 4.5:1); the dashed outline says
    // the field rests.
    let ink = if enabled { p.ink } else { p.dim };
    sans(11.5, ink, Weight::Regular).put(
        b,
        s,
        m,
        (x + 11.0, y + h * 0.5 + 11.5 * 0.36),
        w - 32.0,
        Align2::LEFT_CENTER,
        Src::Str(text),
    );
    let (cx, cy) = (x + w - 13.0, y + h * 0.5);
    let chev = if enabled {
        p.dim
    } else {
        with_alpha(p.dim, 0.4)
    };
    b.segment(
        m.p(cx - 4.0, cy - 2.0),
        m.p(cx, cy + 2.5),
        1.5 * k,
        chev,
        true,
    );
    b.segment(
        m.p(cx, cy + 2.5),
        m.p(cx + 4.0, cy - 2.0),
        1.5 * k,
        chev,
        true,
    );
    if st.focused {
        crate::kit::focus_ring(b, r, rr, s);
    }
}

// ---- controls --------------------------------------------------------------------------

/// A segmented pill at board `r` that sets the stepped parameter `key`: drawn as the board
/// draws it, each segment's word and what it does on the help line, the parameter's menu
/// and learn. Returns the segment clicked (not the chosen one).
#[allow(clippy::too_many_arguments)]
pub(super) fn seg_param(
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &TerminusInk,
    host: &mut dyn FxHost,
    key: &'static str,
    r: (f32, f32, f32, f32),
    labels: &[Src<'static>],
    tips: &[&'static str],
    chosen: usize,
    out: &mut [Rect],
) -> Option<usize> {
    let name = host
        .spec()
        .param(key)
        .map_or("", |i| frame::tr(i.label_key));
    let id = ui.id().with(("terminus-seg", key));
    let (resp, clicked) = seg_ui(ui, s, m, p, id, name, r, labels, tips, chosen, out);
    let learnt = controls::stepped_offer(ui, s, host, key, name, &resp);
    clicked.filter(|_| !learnt)
}

/// A segmented pill at board `r` for the face's own choices (the view, the span): drawn,
/// hovered and clicked. Returns its response and the segment clicked (not the chosen one).
#[allow(clippy::too_many_arguments)]
pub(super) fn seg_ui(
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &TerminusInk,
    id: egui::Id,
    name: &str,
    r: (f32, f32, f32, f32),
    labels: &[Src<'static>],
    tips: &[&'static str],
    chosen: usize,
    out: &mut [Rect],
) -> (egui::Response, Option<usize>) {
    let rect = m.r(r.0, r.1, r.2, r.3);
    let n = labels.len().max(1);
    let cw = r.2 / n as f32;
    for (i, o) in out.iter_mut().enumerate().take(n) {
        *o = m.r(r.0 + i as f32 * cw, r.1, cw, r.3);
    }
    let resp = ui.interact(rect, id, Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::RadioGroup, true, name));
    let at = |q: Pos2| (((q.x - rect.left()) / (cw * m.k)).max(0.0) as usize).min(n - 1);
    let hovered = resp.hover_pos().map(at);
    with_brush(ui.painter(), |b| {
        seg(b, s, m, p, r, labels, chosen, hovered, 11.5);
        if resp.has_focus() {
            crate::kit::focus_ring(b, rect, r.3 * 0.5 * m.k, s);
        }
    });
    if let Some(i) = hovered {
        let tip = tips.get(i).map_or("", |k| frame::tr(k));
        match labels[i] {
            Src::Key(k) => hint::set_text(ui.ctx(), frame::tr(k), tip, Caps::NONE),
            _ => hint::set_text(ui.ctx(), name, tip, Caps::NONE),
        }
    }
    let clicked = if resp.clicked() {
        resp.interact_pointer_pos()
            .or(resp.hover_pos())
            .map(at)
            .filter(|i| *i != chosen)
    } else {
        None
    };
    (resp, clicked)
}

/// A switch pill at board `r` bound to the on/off parameter `key`: drawn, its help, the
/// parameter's menu and learn; a click flips it (one undo step).
#[allow(clippy::too_many_arguments)]
pub(super) fn switch_ui(
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &TerminusInk,
    host: &mut dyn FxHost,
    key: &'static str,
    r: (f32, f32, f32, f32),
    word: Src<'static>,
    tip: &'static str,
) -> Rect {
    let rect = m.r(r.0, r.1, r.2, r.3);
    let on = host.spec().get(key) >= 0.5;
    let resp = ui.interact(rect, ui.id().with(("terminus-switch", key)), Sense::click());
    let name = host
        .spec()
        .param(key)
        .map_or("", |i| frame::tr(i.label_key));
    resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, on, name));
    let st = KitState::of(&resp, false).lit(on);
    with_brush(ui.painter(), |b| {
        pill(b, s, m, p, r, word, on, true, 11.5, st)
    });
    if resp.hovered() {
        hint::set_text(ui.ctx(), name, frame::tr(tip), Caps::NONE);
    }
    let learnt = controls::stepped_offer(ui, s, host, key, name, &resp);
    if resp.clicked() && !learnt {
        host.set(key, if on { 0.0 } else { 1.0 }, None);
    }
    rect
}

/// A pill at board `r` for the face's own action or toggle (Reset, Pause, Follow, Whole
/// song…): drawn, its help; its response.
#[allow(clippy::too_many_arguments)]
pub(super) fn act_ui(
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &TerminusInk,
    id: &'static str,
    r: (f32, f32, f32, f32),
    word: Src<'_>,
    (on, switch, size): (bool, bool, f32),
    (name, tip): (&str, &str),
) -> egui::Response {
    let rect = m.r(r.0, r.1, r.2, r.3);
    let resp = ui.interact(rect, ui.id().with(("terminus-act", id)), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Button, true, on, name));
    let st = KitState::of(&resp, false).lit(on);
    with_brush(ui.painter(), |b| {
        pill(b, s, m, p, r, word, on, switch, size, st)
    });
    if resp.hovered() {
        hint::set_text(ui.ctx(), name, tip, Caps::NONE);
    }
    resp
}

/// A menu field at board `r` with `text`: its response and, while open, where its list goes.
#[allow(clippy::too_many_arguments)]
pub(super) fn menu_ui(
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &TerminusInk,
    r: (f32, f32, f32, f32),
    id: egui::Id,
    text: &str,
    (name, tip): (&str, &str),
    enabled: bool,
) -> (Rect, egui::Response, Option<controls::Anchor>) {
    let rect = m.r(r.0, r.1, r.2, r.3);
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let resp = ui.interact(rect, id, sense);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, name));
    let open_id = id.with("open");
    let mut open = enabled && ui.data(|d| d.get_temp::<bool>(open_id)).unwrap_or(false);
    if resp.clicked() && enabled {
        open = !open;
        ui.data_mut(|d| d.insert_temp(open_id, open));
    }
    let st = KitState::of(&resp, open);
    with_brush(ui.painter(), |b| menu(b, s, m, p, r, text, enabled, st));
    if resp.hovered() {
        hint::set_text(ui.ctx(), name, tip, Caps::NONE);
    }
    let at = open.then(|| controls::Anchor {
        at: rect.left_bottom(),
        field: rect,
    });
    (rect, resp, at)
}

/// A well `W` × `H` at the foot of a cell `CW` wide, centred: where a hero's value reads and
/// is typed.
pub(super) fn foot<const W: u32, const H: u32, const CW: u32>(rect: Rect, _s: &Style) -> Rect {
    let kk = rect.width() / CW as f32;
    Rect::from_min_size(
        pos2(
            rect.center().x - W as f32 * 0.5 * kk,
            rect.bottom() - H as f32 * kk,
        ),
        vec2(W as f32, H as f32) * kk,
    )
}

/// The part `(X, Y, W, H)` of a cell `CW` wide: where a ring's value reads and is typed.
pub(super) fn part_of<const X: u32, const Y: u32, const W: u32, const H: u32, const CW: u32>(
    rect: Rect,
    _s: &Style,
) -> Rect {
    let kk = rect.width() / CW as f32;
    Rect::from_min_size(
        rect.min + vec2(X as f32, Y as f32) * kk,
        vec2(W as f32, H as f32) * kk,
    )
}

/// A knob on the face with every gesture of the kit's cell, drawn by `paint` in the cell
/// at board `cell`; `pill` writes its value; the help line says what it does.
#[allow(clippy::too_many_arguments)]
pub(super) fn knob_ui(
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    host: &mut dyn FxHost,
    key: &'static str,
    cell: (f32, f32, f32, f32),
    value: fn(Rect, &Style) -> Rect,
    pill: controls::Pill<'_>,
    paint: bd::Paint<'_>,
) -> Rect {
    let r = m.r(cell.0, cell.1, cell.2, cell.3);
    bd::knob(ui, s, host, key, pill, r, value, paint);
    if ui.rect_contains_pointer(r) && !ui.input(|i| i.pointer.any_down()) {
        let spec = host.spec();
        if let Some(info) = spec.param(key) {
            let v = spec.get(key);
            hint::set(
                ui.ctx(),
                frame::tr(info.label_key),
                Caps::PARAM,
                false,
                |b| {
                    pill(v, b);
                    b.push_str("  \u{b7}  ");
                    b.push_str(frame::tr(super::tip_of(key)));
                    Ok(())
                },
            );
        }
    }
    r
}

// ---- pills (what a knob's value reads) -------------------------------------------------

fn pill_gain(v: f32, b: &mut String) {
    let _ = write!(b, "+{v:.1} dB");
}

fn pill_ceiling_tp(v: f32, b: &mut String) {
    let _ = write!(b, "{} dBTP", Signed(v));
}

fn pill_ceiling_db(v: f32, b: &mut String) {
    let _ = write!(b, "{} dB", Signed(v));
}

fn pill_look(v: f32, b: &mut String) {
    let _ = write!(b, "{v:.2} ms");
}

fn pill_ms(v: f32, b: &mut String) {
    controls::write_readout(v, "ms", b);
}

fn pill_pct(v: f32, b: &mut String) {
    let _ = write!(b, "{:.0} %", v * 100.0);
}

fn pill_clip(v: f32, b: &mut String) {
    if v <= 0.0 {
        b.push_str(frame::tr("lim.off"));
    } else {
        pill_pct(v, b);
    }
}

/// The target's well: the number alone (its name beside it says what it is).
pub(super) fn pill_target(v: f32, b: &mut String) {
    let _ = write!(b, "{}", Signed(v));
}

// ---- the heroes ------------------------------------------------------------------------

/// A hero of the signal path in its panel at board `x`, `w` wide: its name, the big ring at
/// the ceiling's height, its range's ends, its value in a well; under it the switch that
/// acts at that same point (the DC filter before the gain, true peak at the ceiling).
#[allow(clippy::too_many_arguments)]
fn hero(
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &TerminusInk,
    host: &mut dyn FxHost,
    (key, x, w): (&'static str, f32, f32),
    ends: [&'static str; 2],
    pill: controls::Pill<'_>,
    (switch, word, tip): (&'static str, Src<'static>, &'static str),
) -> (Rect, Rect) {
    let cx = x + w * 0.5;
    let cy = LY;
    let cell = (cx - 56.0, 54.0, 112.0, cy + 82.0 - 54.0);
    let name = host
        .spec()
        .param(key)
        .map(|i| i.label_key)
        .unwrap_or("fx.lim.gain");
    let paint = |b: &mut Brush, _r: Rect, s: &Style, st: KitState, l: &CellLook<'_>| {
        let Some(kl) = bd::look(l) else {
            return;
        };
        put(
            b,
            s,
            m,
            &sans(14.0, p.label, Weight::SemiBold),
            (cx, 72.0),
            egui::Align::Center,
            Src::Key(name),
        );
        let c = m.p(cx, cy);
        ring(
            b,
            m,
            p,
            c,
            46.0,
            kl.value,
            kl.default,
            5.0,
            st.hovered || st.active,
        );
        let ends_w = mono(11.0, p.dim);
        put(
            b,
            s,
            m,
            &ends_w,
            (cx - 38.0, cy + 50.0),
            egui::Align::Center,
            Src::Str(ends[0]),
        );
        put(
            b,
            s,
            m,
            &ends_w,
            (cx + 38.0, cy + 50.0),
            egui::Align::Center,
            Src::Str(ends[1]),
        );
        let wr = m.r(cx - 46.0, cy + 58.0, 92.0, 24.0);
        part::well(b, wr, 3.0 * m.k, p.well, p.well_edge, p.white, m.k);
        value(
            b,
            s,
            m,
            (cx, cy + 58.0 + 12.0 + 4.5),
            egui::Align::Center,
            l.value,
            13.0,
            p.ink,
            p.dim,
        );
        bd::marks(b, c, 54.0 * m.k, s, st, l);
    };
    let r = knob_ui(ui, s, m, host, key, cell, foot::<92, 24, 112>, pill, &paint);
    let sw = switch_ui(
        ui,
        s,
        m,
        p,
        host,
        switch,
        (x + 9.0, 260.0, w - 18.0, 24.0),
        word,
        tip,
    );
    (r, sw)
}

/// A setting on the deck at board `x`: its ring, its name and its value at its right.
#[allow(clippy::too_many_arguments)]
fn side(
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &TerminusInk,
    host: &mut dyn FxHost,
    key: &'static str,
    x: f32,
    label: &'static str,
    pill: controls::Pill<'_>,
) -> Rect {
    let (cx, cy, r) = (x + 29.0, 577.0, 27.0);
    let paint = |b: &mut Brush, _r: Rect, s: &Style, st: KitState, l: &CellLook<'_>| {
        let Some(kl) = bd::look(l) else {
            return;
        };
        let c = m.p(cx, cy);
        ring(
            b,
            m,
            p,
            c,
            r,
            kl.value,
            kl.default,
            3.6,
            st.hovered || st.active,
        );
        sans(11.5, p.label, Weight::Regular).put(
            b,
            s,
            m,
            (x + 69.0, 574.0),
            66.0,
            Align2::LEFT_CENTER,
            Src::Key(label),
        );
        value(
            b,
            s,
            m,
            (x + 69.0, 591.0),
            egui::Align::Min,
            l.value,
            12.5,
            p.ink,
            p.dim,
        );
        bd::marks(b, c, (r + 6.0) * m.k, s, st, l);
    };
    knob_ui(
        ui,
        s,
        m,
        host,
        key,
        (x, 546.0, 132.0, 62.0),
        part_of::<66, 34, 64, 16, 132>,
        pill,
        &paint,
    )
}

// ---- the face --------------------------------------------------------------------------

/// Everything the face draws and reaches, in `body`.
#[allow(clippy::too_many_arguments)]
pub(super) fn body_ui(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    body: Rect,
    tel: &[f32; 64],
    ls: &LimSettings,
) {
    let m = Map::window(body);
    let time = ui.input(|i| i.time);
    let s = super::super::modfx::faced(s).scaled(m.k);
    let p = ink();
    let song = super::song_ctx(host, st);
    let playing = host.transport().playing_at.is_some();
    // The meters as far down as anything shows them (the frame's meter too): past that a
    // falling peak no longer asks for frames.
    let floor = |v: f32| v.max(-72.0);
    let meters = [
        floor(st.meter_out[0]),
        floor(st.meter_out[1]),
        st.meter_gr[0].max(0.0),
        st.meter_gr[1].max(0.0),
        floor(st.hold[0].0),
        floor(st.hold[1].0),
    ];
    st.face.take(&st.live, st.total, meters, playing, time);
    if st.view == super::View::Song && st.follow {
        st.song_start = song.playhead - st.song_len * 0.85;
    }
    with_brush(&ui.painter_at(body), |b| {
        let key = (body, p);
        let face = &mut st.face;
        if face.baked_for != Some(key) || !b.replay(&face.baked) {
            face.baked = b.record(|b| case(b, &m, &p));
            face.baked_for = Some(key);
        }
    });
    let tp = ls.true_peak;
    let (g, dc) = hero(
        ui,
        &s,
        &m,
        &p,
        host,
        ("gain", 16.0, 120.0),
        ["0", "30"],
        &pill_gain,
        ("dc", Src::Key("fx.lim.dc"), "fx.lim.dc_tip"),
    );
    let (c, tpr) = hero(
        ui,
        &s,
        &m,
        &p,
        host,
        ("ceiling", 738.0, 118.0),
        ["\u{2212}30", "0"],
        if tp {
            &pill_ceiling_tp
        } else {
            &pill_ceiling_db
        },
        ("tp", Src::Key("fx.lim.tp"), "fx.lim.tp_tip"),
    );
    let h = &mut st.face.hits;
    (h.gain, h.dc, h.ceiling, h.tp) = (g, dc, c, tpr);
    super::glass::glass(host, st, ui, &s, &m, &p, ls, &song, tel);
    super::glass::meters(st, ui, &s, &m, &p, ls);
    super::delivery::delivery(host, st, ui, &s, &m, &p, ls, &song);
    deck(host, st, ui, &s, &m, &p, ls);
}

/// The deck: Style with its engine's words, the output, the seven rings.
#[allow(clippy::too_many_arguments)]
fn deck(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &TerminusInk,
    ls: &LimSettings,
) {
    with_brush(ui.painter(), |b| {
        heading(b, s, m, p, (28.0, 477.0), Src::Key("fx.lim.style"));
        heading(b, s, m, p, (440.0, 477.0), Src::Key("lim.card.output"));
    });
    // Style: five pills, what the chosen one's engine does in one line (the whole of it,
    // and what the style is for, on the help line).
    let idx = ls.style.index().min(4);
    let labels = super::STYLE_KEYS.map(Src::Key);
    let mut hits = [Rect::NOTHING; 5];
    if let Some(i) = seg_param(
        ui,
        s,
        m,
        p,
        host,
        "style",
        (28.0, 483.0, 390.0, 24.0),
        &labels,
        &super::STYLE_USE_KEYS,
        idx,
        &mut hits,
    ) {
        host.set("style", i as f32, None);
    }
    st.face.hits.style = hits;
    style_line(st, ui, s, m, p, ls, idx);

    // The output: Δ, what you hear, the trigger, dither and its shaping.
    st.face.hits.delta = switch_ui(
        ui,
        s,
        m,
        p,
        host,
        "delta",
        (440.0, 483.0, 88.0, 24.0),
        Src::Key("fx.lim.delta"),
        "fx.lim.delta_tip",
    );
    let monitor = host.spec().get("monitor").round().clamp(0.0, 2.0) as usize;
    let labels = super::MONITOR_KEYS.map(Src::Key);
    let mut hits = [Rect::NOTHING; 3];
    if let Some(i) = seg_param(
        ui,
        s,
        m,
        p,
        host,
        "monitor",
        (538.0, 483.0, 216.0, 24.0),
        &labels,
        &super::MONITOR_TIPS,
        monitor,
        &mut hits,
    ) {
        host.set("monitor", i as f32, None);
    }
    st.face.hits.monitor = hits;
    trigger(host, st, ui, s, m, p);
    dither(host, st, ui, s, m, p, ls);

    // The seven rings.
    let rings: [(&str, controls::Pill<'_>); 7] = [
        ("fx.lim.look", &pill_look),
        ("fx.lim.att", &pill_ms),
        ("fx.lim.rel", &pill_ms),
        ("fx.lim.knee", &knee),
        ("fx.lim.clip", &pill_clip),
        ("fx.lim.link_t.short", &pill_pct),
        ("fx.lim.link_r.short", &pill_pct),
    ];
    for (i, (label, pill)) in rings.into_iter().enumerate() {
        let x = 30.0 + i as f32 * 136.0;
        st.face.hits.rings[i] = side(ui, s, m, p, host, RINGS[i], x, label, pill);
    }
}

fn knee(v: f32, b: &mut String) {
    if v < 0.05 {
        b.push_str(frame::tr("lim.hard"));
    } else {
        let _ = write!(b, "{v:.1} dB");
    }
}
/// The style's engine in one line of words (the board's), the longest form that fits the
/// pills' width: its attack, its transients, its release.
fn style_words(style: cantus_dsp::terminus::LimStyle, cut: usize) -> String {
    use crate::i18n::{t, tf};
    let sp = style.spec();
    let ramp = if sp.s_curve {
        t("face.terminus.w.s_curve")
    } else {
        tf(
            "face.terminus.w.straight",
            &[("pct", &format!("{:.0}", sp.ramp * 100.0))],
        )
    };
    let transient = tf(
        "face.terminus.w.transient",
        &[("ms", &format!("{}", sp.transient_release_ms))],
    );
    let x = format!("{}", 1.0 + sp.program);
    let release = if (sp.attack_scale - 1.0).abs() < 1e-3 {
        if sp.program > 0.0 {
            tf("face.terminus.w.slows", &[("x", &x)])
        } else if sp.program < 0.0 {
            tf("face.terminus.w.quickens", &[("x", &x)])
        } else {
            t("face.terminus.w.as_set")
        }
    } else {
        let base = if sp.attack_scale == 0.0 {
            t("face.terminus.w.takes_all")
        } else {
            tf(
                "face.terminus.w.scale",
                &[("x", &format!("{}", sp.attack_scale))],
            )
        };
        if sp.program > 0.0 && cut == 0 {
            format!("{base}, {}", tf("face.terminus.w.then_slows", &[("x", &x)]))
        } else if sp.program < 0.0 && cut == 0 {
            format!(
                "{base}, {}",
                tf("face.terminus.w.then_quickens", &[("x", &x)])
            )
        } else {
            base
        }
    };
    match cut {
        0 | 1 => format!("{ramp} \u{b7} {transient} \u{b7} {release}"),
        _ => format!("{ramp} \u{b7} {release}"),
    }
}

/// The style's line under its pills: the longest of its forms that fits; the whole of its
/// engine and what it is for on the help line.
#[allow(clippy::too_many_arguments)]
fn style_line(
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &TerminusInk,
    ls: &LimSettings,
    idx: usize,
) {
    let lang = crate::i18n::locale();
    let key = (idx, lang, m.tk.to_bits());
    let words = sans(11.5, p.dim, Weight::Regular);
    with_brush(ui.painter(), |b| {
        if st.face.style_words.as_ref().map(|w| w.0) != Some(key) {
            let mut chosen = style_words(ls.style, 2);
            for cut in 0..2 {
                let text = style_words(ls.style, cut);
                if text_w(b, s, m, &words, Src::Str(&text)) <= 390.0 {
                    chosen = text;
                    break;
                }
            }
            st.face.style_words = Some((key, chosen));
        }
        if let Some((_, text)) = &st.face.style_words {
            words.put(
                b,
                s,
                m,
                (28.0, 527.0),
                392.0,
                Align2::LEFT_CENTER,
                Src::Str(text),
            );
        }
    });
    if ui.rect_contains_pointer(m.r(28.0, 515.0, 390.0, 16.0)) {
        let name = frame::tr(super::STYLE_KEYS[idx]);
        let what = frame::tr(super::STYLE_USE_KEYS[idx]);
        let engine = super::style_words(ls.style);
        hint::set(ui.ctx(), name, Caps::NONE, false, |b| {
            write!(b, "{what}  \u{b7}  {engine}")
        });
    }
}

/// What triggers the limiting: any strip of the desk (Cantus), or the plug-in's sidechain
/// input, switched on (another DAW routes it).
fn trigger(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &TerminusInk,
) {
    use super::super::host::{KeySource, KeyTarget};
    use crate::i18n::{t, tf};
    let lang = crate::i18n::locale();
    let rev = host.revision();
    if st.words.key.as_ref().is_none_or(|(r, _)| *r != rev) {
        st.words.key = Some((rev, host.key_source()));
    }
    if st.words.trigger != Some((rev, lang)) {
        let src = match st.words.key.as_ref().and_then(|(_, k)| k.as_ref()) {
            Some(KeySource::Strips {
                current: Some(_),
                label,
                ..
            }) => label.clone(),
            Some(KeySource::Switch(true)) => t("export.sidechain.external"),
            _ => t("lim.trigger_own"),
        };
        st.words.trigger_text = tf("lim.trigger_field", &[("src", &src)]);
        st.words.trigger = Some((rev, lang));
    }
    let r = (764.0, 483.0, 208.0, 24.0);
    let id = ui.id().with("terminus-trigger");
    let names = (frame::tr("lim.trigger"), frame::tr("lim.trigger_tip"));
    let mut target = None;
    match st.words.key.as_ref().and_then(|(_, k)| k.as_ref()) {
        Some(KeySource::Strips {
            current, options, ..
        }) => {
            let current = *current;
            let (rect, _, at) = menu_ui(ui, s, m, p, r, id, &st.words.trigger_text, names, true);
            st.face.hits.trigger = rect;
            if let Some(at) = at {
                let mut items = vec![frame::radio(Src::Key("lim.trigger_own"), current.is_none())];
                items.extend(
                    options
                        .iter()
                        .map(|(sid, text)| frame::radio(Src::Str(text), current == Some(*sid))),
                );
                if let Some(i) = controls::list(ui, s, id, at, r.2.max(180.0), &items) {
                    target = Some(KeyTarget::Strip(if i == 0 {
                        None
                    } else {
                        options.get(i - 1).map(|o| o.0)
                    }));
                }
            }
        }
        Some(KeySource::Switch(on)) => {
            let on = *on;
            let (rect, _, at) = menu_ui(ui, s, m, p, r, id, &st.words.trigger_text, names, true);
            st.face.hits.trigger = rect;
            if let Some(at) = at {
                let items = [
                    frame::radio(Src::Key("lim.trigger_own"), !on),
                    frame::radio(Src::Key("export.sidechain.external"), on),
                ];
                if let Some(i) = controls::list(ui, s, id, at, r.2.max(180.0), &items) {
                    target = Some(KeyTarget::Switch(i == 1));
                }
            }
        }
        None => {
            let (rect, _, _) = menu_ui(ui, s, m, p, r, id, &st.words.trigger_text, names, false);
            st.face.hits.trigger = rect;
        }
    }
    if let Some(t) = target {
        host.set_key_source(t);
    }
}

/// Dither (off, or a word length) and its noise shaping, disabled while it does not dither.
#[allow(clippy::too_many_arguments)]
fn dither(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &TerminusInk,
    ls: &LimSettings,
) {
    use crate::i18n::{t, tf};
    use cantus_dsp::terminus::DITHER_BITS;
    let lang = crate::i18n::locale();
    let shape = host.spec().get("shape").round().clamp(0.0, 2.0) as usize;
    let bits = |i: usize| {
        if i == 0 {
            t("lim.off")
        } else {
            tf("lim.bits", &[("n", &DITHER_BITS[i])])
        }
    };
    let key = (ls.dither, shape, lang);
    if st.face.fields.as_ref().map(|f| f.0) != Some(key) {
        let d = tf("lim.dither_field", &[("v", &bits(ls.dither))]);
        let sh = tf(
            "face.terminus.shaping",
            &[("v", &t(super::SHAPE_KEYS[shape]))],
        );
        st.face.fields = Some((key, d, sh));
    }
    let (dtext, stext) = st
        .face
        .fields
        .as_ref()
        .map(|f| (f.1.clone(), f.2.clone()))
        .unwrap_or_default();
    // Dither.
    let r = (440.0, 512.0, 260.0, 24.0);
    let id = ui.id().with("terminus-dither");
    let name = frame::tr("fx.lim.dither");
    let (rect, resp, at) = menu_ui(
        ui,
        s,
        m,
        p,
        r,
        id,
        &dtext,
        (name, frame::tr("fx.lim.dither_tip")),
        true,
    );
    st.face.hits.dither = rect;
    let _ = controls::stepped_offer(ui, s, host, "dither", name, &resp);
    if let Some(at) = at {
        let names: Vec<String> = (0..DITHER_BITS.len()).map(bits).collect();
        let items: Vec<_> = names
            .iter()
            .enumerate()
            .map(|(i, n)| frame::radio(Src::Str(n), ls.dither == i))
            .collect();
        if let Some(i) = controls::list(ui, s, id, at, r.2, &items) {
            host.set("dither", i as f32, None);
        }
    }
    // Its shaping, when it dithers.
    let dithers = ls.dither > 0;
    let r = (710.0, 512.0, 262.0, 24.0);
    let id = ui.id().with("terminus-shape");
    let name = frame::tr("fx.lim.shape");
    let tip = frame::tr(if dithers {
        super::SHAPE_TIPS[shape]
    } else {
        "lim.shape.idle"
    });
    let (rect, resp, at) = menu_ui(ui, s, m, p, r, id, &stext, (name, tip), dithers);
    st.face.hits.shape = rect;
    let _ = controls::stepped_offer(ui, s, host, "shape", name, &resp);
    if let Some(at) = at {
        let items: [_; 3] =
            std::array::from_fn(|i| frame::radio(Src::Key(super::SHAPE_KEYS[i]), shape == i));
        if let Some(i) = controls::list(ui, s, id, at, r.2, &items) {
            host.set("shape", i as f32, None);
        }
    }
}
