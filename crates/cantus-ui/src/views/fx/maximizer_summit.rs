//! Culmen as **the summit** (round 51, ADR 0190's way; the approved board
//! `docs/round51/faces3/culmen-A.png`, «Cumbre», with its Paper and Night rooms): a mastering
//! rack in deep sapphire lacquer between two rack ears. The loudness first, top left — a tall
//! column where the momentary and short-term bars climb to the target (the summit mark), the
//! integrated value big with its verdict, every reading in words, *Learn drive* and *Reset* —
//! and beside it the gain over time, the hero display: the output's peaks over the input's,
//! the brickwall's reduction hanging from the top, the ceiling a line you drag, a lane per
//! band (`maximizer_glass.rs`). Under them three modules: the Brickwall (Drive the one big
//! LED-ring encoder, Ceiling, the character as five lamp keys, the rest in one row), the
//! Bands (a module per band with its on and solo lamps, its two-sided curve and what it took,
//! the splits between them; the selected band large with its thresholds and ranges dragged on
//! it, every number in a well, where it listens and its four encoders —
//! `maximizer_deck.rs`) and what you Hear.
//!
//! Its skin is the unit's (ADR 0074's sheet): lacquer, rack ears, a fluorescent display that
//! stays dark in every theme, LED-ring encoders, lamp keys, wide light capitals. Every ink is
//! the board's (`skin::boards_culmen`'s three rooms).
//!
//! Everything it shows is the unit's: the parameters, and the telemetry's columns (output and
//! input peaks, the brickwall's reduction, each band's gain, the loudness energies) and band
//! levels. It moves only while sound comes through; silent, it holds and asks for no frame
//! (ADR 0192).

use super::super::board::{self as bd, Map, Words};
use super::super::controls;
use super::super::frame;
use super::super::host::FxHost;
use super::{deck, glass, State, HISTORY};
use crate::kit::board as part;
use crate::kit::brush::Baked;
use crate::kit::cell::CellLook;
use crate::kit::color::{mix, with_alpha};
use crate::kit::hint::{self, Caps};
use crate::kit::menu::Item;
use crate::kit::skin::boards::{CulmenInk, CulmenPal, CULMEN_ROOMS};
use crate::kit::skin::Weight;
use crate::kit::text::Src;
use crate::kit::{with_brush, Brush, Fill, State as KitState, Style};
use cantus_dsp::culmen::telemetry::{Column, LEVELS};
use cantus_dsp::culmen::MaxSettings;
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect, Sense};
use std::collections::VecDeque;
use std::fmt::Write as _;

/// The window the board was drawn on.
pub const WINDOW: (f32, f32) = (1240.0, 720.0);
/// The loudness display and the gain over time (x, y, w, h on the board).
pub const LOUD: (f32, f32, f32, f32) = (30.0, 48.0, 318.0, 282.0);
pub const HIST: (f32, f32, f32, f32) = (360.0, 48.0, 850.0, 282.0);
/// The three modules.
pub const WALL: (f32, f32, f32, f32) = (30.0, 342.0, 470.0, 346.0);
pub const BANDS: (f32, f32, f32, f32) = (512.0, 342.0, 488.0, 346.0);
pub const HEAR: (f32, f32, f32, f32) = (1012.0, 342.0, 198.0, 346.0);
/// Silent columns the glass keeps taking after the sound stops (three seconds: the
/// momentary and short-term readings fall to rest); past them it holds (ADR 0192).
pub const TAIL: usize = 300;
/// How long the face may wait for the next column before it rests.
const STALE_S: f64 = 0.25;

/// What is being dragged on the displays.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Grab {
    /// The ceiling line on the gain over time.
    Ceiling,
    /// A threshold point on the selected band's curve: the lower one when `true`.
    Thr(bool),
    /// A side's slope: the lower one when `true`.
    Ratio(bool),
    /// A side's range, its dashed limit line: the lower one when `true`.
    Range(bool),
}

/// Where each control was drawn last frame (tests point at them).
#[derive(Copy, Clone, Debug)]
pub struct Hits {
    // The loudness.
    pub target_menu: Rect,
    pub target: Rect,
    pub learn: Rect,
    pub reset: Rect,
    pub column: Rect,
    // The gain over time: the plot (the ceiling is dragged on it).
    pub history: Rect,
    // The brickwall.
    pub drive: Rect,
    pub ceiling: Rect,
    pub style: [Rect; 5],
    pub look: Rect,
    pub lim_att: Rect,
    pub lim_rel: Rect,
    pub link_t: Rect,
    pub link_r: Rect,
    pub clip: Rect,
    // The bands.
    pub count: [Rect; 3],
    pub xmode: Rect,
    pub slope: [Rect; 4],
    pub modules: [Rect; 4],
    pub on: [Rect; 4],
    pub solo: [Rect; 4],
    pub splits: [Rect; 2],
    pub curve: Rect,
    /// The curve's plot (−60 … 0 dB on both axes).
    pub plot: Rect,
    pub place: [Rect; 3],
    /// Threshold, ratio, range above; then below.
    pub wells: [Rect; 6],
    pub knee: Rect,
    pub att: Rect,
    pub rel: Rect,
    pub gain: Rect,
    // Hear.
    pub monitor: [Rect; 3],
    pub delta: Rect,
    pub tp: Rect,
    pub dc: Rect,
    pub dither: Rect,
    pub shape: Rect,
}

impl Default for Hits {
    fn default() -> Self {
        let n = Rect::NOTHING;
        Hits {
            target_menu: n,
            target: n,
            learn: n,
            reset: n,
            column: n,
            history: n,
            drive: n,
            ceiling: n,
            style: [n; 5],
            look: n,
            lim_att: n,
            lim_rel: n,
            link_t: n,
            link_r: n,
            clip: n,
            count: [n; 3],
            xmode: n,
            slope: [n; 4],
            modules: [n; 4],
            on: [n; 4],
            solo: [n; 4],
            splits: [n; 2],
            curve: n,
            plot: n,
            place: [n; 3],
            wells: [n; 6],
            knee: n,
            att: n,
            rel: n,
            gain: n,
            monitor: [n; 3],
            delta: n,
            tp: n,
            dc: n,
            dither: n,
            shape: n,
        }
    }
}

/// What the face shows now (tests read it).
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct Now {
    /// The columns the glass draws, and the silent ones it has held back since the tail.
    pub columns: usize,
    pub held_back: usize,
    /// The newest column drawn.
    pub last: Column,
    /// Each band's level when sound last came (the dots on the curves), dB.
    pub levels: [f32; 4],
    /// The band the editor shows (the selected one, or the full band when it is not in
    /// use).
    pub band: usize,
    /// Sound has come since the editor opened (the levels are real).
    pub heard: bool,
    /// The verdict passes.
    pub pass: bool,
}

/// What the face remembers between frames.
#[derive(Debug, Default)]
pub struct Face {
    pub hits: Hits,
    pub now: Now,
    /// The columns the glass draws: the history's, a long silence's held back.
    pub(super) hist: VecDeque<Column>,
    /// The history's column count when last taken, and the silent columns since sound.
    cols: u64,
    quiet: usize,
    /// When a column that the glass draws last came.
    moved_at: Option<f64>,
    pub(super) drag: Option<Grab>,
    /// The lacquer, the ears and the plates as drawn, and what they were drawn for.
    baked: Baked,
    baked_for: Option<(Rect, CulmenInk)>,
    /// Words with numbers, written here (no allocation once grown).
    pub(super) buf: String,
    /// The verdict's words, per what it says and the language.
    pub(super) verdict: Option<(VerdictKey, crate::i18n::Locale, Verdict, String)>,
    /// The target's name, per target, ceiling and language.
    pub(super) target: Option<(u32, u32, crate::i18n::Locale, String)>,
}

/// The verdict's key: integrated (1/20 LU), true peak (1/200 dB), target, ceiling.
pub(super) type VerdictKey = (Option<i64>, i32, u32, u32);

/// How the loudness stands against the target.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub enum Verdict {
    /// Nothing measured yet.
    #[default]
    None,
    /// Within the target's tolerance, its true peak under the ceiling.
    Pass,
    /// Off the target, or its true peak over the ceiling.
    Fail,
}

/// Whether a column carries sound (or the stages still move it).
pub fn sounds(c: &Column) -> bool {
    c.input_db > -96.0 || c.output_db > -96.0 || c.limit_db > 0.01
}

impl Face {
    /// Sound came through lately, something is dragged: frames wanted.
    pub fn live(&self) -> bool {
        self.moved_at.is_some() || self.drag.is_some()
    }

    /// Take the columns the history gained since last frame, at `now` (seconds): each into
    /// the glass while sound comes and for the tail after it; past the tail, held back.
    fn take(&mut self, hist: &VecDeque<Column>, cols: u64, tel: &[f32; 64], now: f64) {
        if cols < self.cols {
            // A new stream (the engine was reset): start over.
            self.hist.clear();
            self.quiet = 0;
            self.cols = 0;
        }
        let new = (cols - self.cols).min(hist.len() as u64) as usize;
        self.cols = cols;
        let mut drawn = false;
        let mut heard = false;
        for c in hist.iter().skip(hist.len() - new) {
            if sounds(c) {
                self.quiet = 0;
                heard = true;
            } else {
                self.quiet += 1;
            }
            if self.quiet > TAIL {
                self.now.held_back += 1;
                continue;
            }
            self.now.held_back = 0;
            if self.hist.len() == HISTORY {
                self.hist.pop_front();
            }
            self.hist.push_back(*c);
            drawn = true;
        }
        if heard {
            self.now.heard = true;
            for (i, l) in self.now.levels.iter_mut().enumerate() {
                *l = tel[LEVELS + i];
            }
        }
        if drawn {
            self.moved_at = Some(now);
        } else if self.moved_at.is_some_and(|w| now - w > STALE_S || now < w) {
            self.moved_at = None;
        }
        self.now.columns = self.hist.len();
        self.now.last = self.hist.back().copied().unwrap_or_default();
    }
}

// ---- words -----------------------------------------------------------------------------

/// Words in the board's sans at `size`, `weight`.
pub(super) fn sans(size: f32, color: Color32, weight: Weight) -> Words {
    Words::new(size, color).weight(weight)
}

/// The skin's wide capitals at `size`, `track` of the size apart, at `weight`.
pub(super) fn caps(size: f32, color: Color32, track: f32, weight: Weight) -> Words {
    Words::new(size, color).weight(weight).caps(size * track)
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

/// Capitals that fit `avail` board points (a language's longer word): the board's
/// tracking; else none; else half a point smaller (never under 11).
#[allow(clippy::too_many_arguments)]
pub(super) fn fit_caps(
    b: &Brush,
    s: &Style,
    m: &Map,
    size: f32,
    color: Color32,
    track: f32,
    weight: Weight,
    src: Src<'_>,
    avail: f32,
) -> Words {
    let w = caps(size, color, track, weight);
    if text_w(b, s, m, &w, src) <= avail {
        return w;
    }
    let w = caps(size, color, 0.0, weight);
    if text_w(b, s, m, &w, src) <= avail || size <= 11.0 {
        return w;
    }
    caps((size - 0.5).max(11.0), color, 0.0, weight)
}

/// A number with a true minus, `d` decimals (a value that rounds to zero has no sign).
pub struct Signed(pub f32, pub usize);

impl std::fmt::Display for Signed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let half = [0.5f32, 0.05, 0.005][self.1.min(2)];
        let v = if self.0.abs() < half { 0.0 } else { self.0 };
        if v < 0.0 {
            write!(f, "\u{2212}{:.*}", self.1, -v)
        } else {
            write!(f, "{:.*}", self.1, v)
        }
    }
}

/// A gain with its sign either way: `+7.0`, `−1.0`, `0.0`.
pub struct Plus(pub f32);

impl std::fmt::Display for Plus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.0 >= 0.05 {
            write!(f, "+{:.1}", self.0)
        } else {
            write!(f, "{}", Signed(self.0, 1))
        }
    }
}

// ---- painters --------------------------------------------------------------------------

/// A sunken well at screen `r`, the board's (its ground, its edge, a light line under it).
pub(super) fn well(b: &mut Brush, m: &Map, p: &CulmenInk, r: Rect) {
    part::well(b, r, 3.0 * m.k, p.well, p.well_edge, p.white, m.k);
}

/// A value and its unit set apart, centred in the screen rect `r`: the number in the sans at
/// `size` (semi-bold), the unit at 11 in the dim ink, 4 points after it.
#[allow(clippy::too_many_arguments)]
pub(super) fn pair_in(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    r: Rect,
    num: &str,
    unit: &str,
    size: f32,
    ink: Color32,
    dim: Color32,
) {
    let value = sans(size, ink, Weight::SemiBold);
    let units = sans(11.0, dim, Weight::Regular);
    let vw = text_w(b, s, m, &value, Src::Str(num)) * m.k;
    let uw = if unit.is_empty() {
        0.0
    } else {
        text_w(b, s, m, &units, Src::Str(unit)) * m.k + 4.0 * m.k
    };
    let x0 = r.center().x - (vw + uw) * 0.5;
    let band = |x: f32, w: f32| Rect::from_min_max(pos2(x, r.top()), pos2(x + w + m.k, r.bottom()));
    // The number's baseline is the board's: the well's middle plus 0.36 of its size.
    let lift = |sz: f32| (size * 0.36 - sz * 0.36) * m.k;
    value.put_in(b, s, m.tk, band(x0, vw), egui::Align::Min, Src::Str(num));
    if !unit.is_empty() {
        let ur = band(x0 + vw + 4.0 * m.k, uw).translate(vec2(0.0, lift(11.0)));
        units.put_in(b, s, m.tk, ur, egui::Align::Min, Src::Str(unit));
    }
}

/// A readout split into its number and its unit: «−14.0 dB» → «−14.0», «dB»; a ratio
/// «1.5:1» → «1.5», «:1» (a stretch «1:2.0» stays whole).
pub(super) fn split(text: &str) -> (&str, &str) {
    if let Some(n) = text.strip_suffix(":1") {
        if !n.contains(':') {
            return (n.trim_end(), ":1");
        }
        return (text, "");
    }
    bd::split(text)
}

/// A disc round `c`, radius `r`, each vertex coloured by `at` (a radial laid as geometry).
pub(super) fn shaded_disc(b: &mut Brush, c: Pos2, r: f32, at: impl Fn(Pos2) -> Color32) {
    const N: usize = 36;
    let cc = at(c);
    let mut prev = part::at(c, r, 0.0);
    for i in 1..=N {
        let q = part::at(c, r, std::f32::consts::TAU * i as f32 / N as f32);
        b.shaded_tri([c, prev, q], [cc, at(prev), at(q)]);
        prev = q;
    }
}

/// The LED-ring encoder (`KnobShape::Custom(led_ring_encoder)`) at screen `c`, radius `r`
/// board points: a ring of LED dots lit from `from` to the value `v` (0…1), a knurled black
/// encoder with a lit rim, its cap, its pointer. The hero has 27 dots, the others 15.
#[allow(clippy::too_many_arguments)]
pub(super) fn encoder(
    b: &mut Brush,
    m: &Map,
    p: &CulmenInk,
    c: Pos2,
    r: f32,
    v: f32,
    from: f32,
    hero: bool,
) {
    let k = m.k;
    let n = if hero { 27 } else { 15 };
    let rr = (r + if hero { 9.0 } else { 7.0 }) * k;
    let rd = if hero { 2.4 } else { 1.9 } * k;
    let (lo, hi) = (v.min(from), v.max(from));
    let moved = (v - from).abs() > 1e-3;
    for i in 0..n {
        let t = i as f32 / (n - 1) as f32;
        let at = part::at(c, rr, part::ang(t));
        let lit = (lo - 1e-6..=hi + 1e-6).contains(&t) && (moved || (t - from).abs() < 1e-6);
        if lit {
            if !p.light {
                b.circle(at, rd * 2.3, Fill::Solid(with_alpha(p.acc, 0.22)));
            }
            b.circle(at, rd, Fill::Solid(p.acc));
        } else {
            b.circle(at, rd, Fill::Solid(p.led_off));
        }
    }
    let rs = r * k;
    part::round_shadow(b, c, rs, 1.5 * k, p.black, 0.55);
    b.circle(
        c,
        rs,
        Fill::V(mix(p.body, p.white, 0.2), mix(p.body, p.black, 0.3)),
    );
    let knurl = mix(p.body, p.white, 0.18);
    let nn = (r * 1.8) as usize;
    for i in 0..nn {
        let a = std::f32::consts::TAU * i as f32 / nn as f32;
        b.segment(
            part::at(c, rs * 0.82, a),
            part::at(c, rs - 1.2 * k, a),
            0.7 * k,
            with_alpha(knurl, 0.8),
            false,
        );
    }
    let cap = rs * 0.74;
    let spot = c + vec2(-0.2 * cap, -0.4 * cap);
    let (top, body) = (mix(p.body, p.white, 0.22), p.body);
    shaded_disc(b, c, cap, |q| {
        mix(top, body, (q.distance(spot) / (1.6 * cap)).clamp(0.0, 1.0))
    });
    b.circle_stroke(c, rs - 0.7 * k, 1.4 * k, p.rim);
    let a = part::ang(v);
    b.segment(
        part::at(c, rs * 0.25, a),
        part::at(c, rs * 0.70, a),
        (r * 0.08).max(1.8) * k,
        p.pointer,
        true,
    );
}

/// A lamp key (`SwitchShape::Lamp`) at board `(x, y, w, h)`: a square key whose word lights,
/// a lamp line along its top; `size` its word's size.
#[allow(clippy::too_many_arguments)]
pub(super) fn lamp_key(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &CulmenInk,
    (x, y, w, h): (f32, f32, f32, f32),
    word: Src<'_>,
    on: bool,
    st: KitState,
) {
    let k = m.k;
    let r = m.r(x, y, w, h);
    let lift = if st.hovered && !on { 0.05 } else { 0.0 };
    let fill = if on {
        Fill::V(mix(p.key_on, p.white, 0.08 + lift), p.key_on)
    } else {
        Fill::V(mix(p.key, p.white, 0.07 + lift), mix(p.key, p.black, 0.18))
    };
    b.rrect(r, 3.0 * k, fill);
    b.rrect_stroke(r, 3.0 * k, 0.8 * k, p.edge);
    b.rrect(
        m.r(x + 6.0, y + 3.0, w - 12.0, 2.4),
        1.2 * k,
        Fill::Solid(if on { p.acc } else { p.led_off }),
    );
    let words = if on {
        sans(11.5, p.ink, Weight::SemiBold)
    } else {
        sans(11.5, p.label, Weight::Regular)
    };
    words.put(
        b,
        s,
        m,
        (x + w * 0.5, y + h * 0.5 + 5.5),
        w - 6.0,
        Align2::CENTER_CENTER,
        word,
    );
    if st.focused {
        crate::kit::focus_ring(b, r, 3.0 * k, s);
    }
}

// ---- controls --------------------------------------------------------------------------

/// What a key stands for: a toggle, or one choice of a group.
#[derive(Copy, Clone)]
pub(super) enum Role {
    /// A stepped parameter on or off (its menu and learn are the parameter's).
    Toggle(&'static str),
    /// One value of the stepped parameter (its menu and learn too).
    Choice(&'static str),
}

/// A lamp key at board `r` that is a control: drawn as the board draws it, its hover help
/// (`name`, `tip`), a stepped parameter's menu and learn. Returns its rect and whether it
/// was clicked (not taken by the learn mode).
#[allow(clippy::too_many_arguments)]
pub(super) fn key_ui(
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &CulmenInk,
    host: &mut dyn FxHost,
    r: (f32, f32, f32, f32),
    word: Src<'_>,
    on: bool,
    role: Role,
    id: egui::Id,
    name: &str,
    tip: &str,
) -> (Rect, bool) {
    let rect = m.r(r.0, r.1, r.2, r.3);
    let resp = ui.interact(rect, id, Sense::click());
    resp.widget_info(|| match role {
        Role::Toggle(_) => egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, on, name),
        Role::Choice(_) => {
            egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, on, name)
        }
    });
    let st = KitState::of(&resp, false).lit(on);
    with_brush(ui.painter(), |b| lamp_key(b, s, m, p, r, word, on, st));
    let learnt = match role {
        Role::Toggle(key) | Role::Choice(key) => {
            let pname = host
                .spec()
                .param(key)
                .map_or(name, |i| frame::tr(i.label_key));
            controls::stepped_offer(ui, s, host, key, pname, &resp)
        }
    };
    if resp.hovered() {
        hint::set_text(ui.ctx(), name, tip, Caps::NONE);
    }
    (rect, resp.clicked() && !learnt)
}

/// A menu field as the board draws it at board `(x, y, w, h)` with `text` (a well, its
/// word, a triangle): its response and, while open, where its list goes.
#[allow(clippy::too_many_arguments)]
pub(super) fn menu_box(
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    (ground, edge, ink, mark): (Color32, Color32, Color32, Color32),
    (x, y, w, h): (f32, f32, f32, f32),
    (text_x, tri_x): (f32, f32),
    id: egui::Id,
    text: &str,
    name: &str,
    tip: &str,
) -> (Rect, egui::Response, Option<controls::Anchor>) {
    let k = m.k;
    let r = m.r(x, y, w, h);
    let resp = ui.interact(r, id, Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, name));
    let open_id = id.with("open");
    let mut open = ui.data(|d| d.get_temp::<bool>(open_id)).unwrap_or(false);
    if resp.clicked() {
        open = !open;
        ui.data_mut(|d| d.insert_temp(open_id, open));
    }
    let st = KitState::of(&resp, open);
    with_brush(ui.painter(), |b| {
        let g = if st.hovered || open {
            mix(ground, ink, 0.06)
        } else {
            ground
        };
        b.rrect(r, 3.0 * k, Fill::Solid(g));
        b.rrect_stroke(r, 3.0 * k, k, edge);
        sans(11.5, ink, Weight::Regular).put(
            b,
            s,
            m,
            (x + text_x, y + h * 0.5 + 4.2),
            w - text_x - tri_x - 6.0,
            Align2::LEFT_CENTER,
            Src::Str(text),
        );
        let (tx, ty) = (x + w - tri_x, y + h * 0.5);
        b.polygon(
            &[
                m.p(tx - 4.0, ty - 3.0),
                m.p(tx + 4.0, ty - 3.0),
                m.p(tx, ty + 3.0),
            ],
            mark,
        );
        if st.focused {
            crate::kit::focus_ring(b, r, 3.0 * k, s);
        }
    });
    if resp.hovered() {
        hint::set_text(ui.ctx(), name, tip, Caps::NONE);
    }
    let at = open.then(|| controls::Anchor {
        at: r.left_bottom(),
        field: r,
    });
    (r, resp, at)
}

/// A stepped parameter as a menu at board `r`: `words` names each value; a choice is one
/// undo step; its menu and learn are the parameter's.
#[allow(clippy::too_many_arguments)]
pub(super) fn choice_menu(
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &CulmenInk,
    host: &mut dyn FxHost,
    r: (f32, f32, f32, f32),
    key: &'static str,
    words: &dyn Fn(usize) -> String,
    count: usize,
    tip: &'static str,
) -> Rect {
    let now = host.spec().get(key).round().max(0.0) as usize;
    let name = host
        .spec()
        .param(key)
        .map_or("", |i| frame::tr(i.label_key));
    let id = ui.id().with(("culmen-menu", key));
    let value = words(now);
    let inks = (p.well, p.well_edge, p.ink, p.dim);
    let (rect, resp, at) = menu_box(
        ui,
        s,
        m,
        inks,
        r,
        (10.0, 14.0),
        id,
        &value,
        name,
        frame::tr(tip),
    );
    let learnt = controls::stepped_offer(ui, s, host, key, name, &resp);
    if let Some(at) = at.filter(|_| !learnt) {
        let labels: Vec<String> = (0..count).map(words).collect();
        let items: Vec<Item<'_>> = labels
            .iter()
            .enumerate()
            .map(|(i, l)| frame::radio(Src::Str(l), i == now))
            .collect();
        if let Some(i) = controls::list(ui, s, id, at, r.2, &items) {
            if i != now {
                host.set(key, i as f32, None);
            }
        }
    }
    rect
}

/// An LED-ring encoder's cell on the board: its parameter, its name, its centre column and
/// the baseline of its name, its radius, its well's width, the cell's width; lit from the
/// middle when `bipolar`; the hero is Drive.
#[derive(Copy, Clone)]
pub(super) struct Enc {
    pub key: &'static str,
    pub label: &'static str,
    pub cx: f32,
    pub top: f32,
    pub r: f32,
    pub ww: f32,
    pub cw: f32,
    pub hero: bool,
    pub bipolar: bool,
    pub track: f32,
    pub value: fn(Rect, &Style) -> Rect,
}

impl Enc {
    /// The encoder's centre, board.
    pub fn centre(&self) -> (f32, f32) {
        (
            self.cx,
            self.top + 14.0 + self.r + if self.hero { 9.0 } else { 7.0 },
        )
    }

    /// The well's top and height.
    pub fn well(&self) -> (f32, f32) {
        let (_, cy) = self.centre();
        if self.hero {
            (cy + self.r + 14.0, 24.0)
        } else {
            (cy + self.r + 11.0, 21.0)
        }
    }

    /// The cell on the board (x, y, w, h): its name to its well's foot.
    pub fn cell(&self) -> (f32, f32, f32, f32) {
        let (wy, wh) = self.well();
        let top = self.top - 12.0;
        (self.cx - self.cw * 0.5, top, self.cw, wy + wh - top)
    }
}

/// A well `W` × `H` at the foot of a cell `CW` wide, centred: where an encoder's value reads
/// and is typed.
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

/// The whole cell: a well that is all value.
pub(super) fn whole(rect: Rect, _s: &Style) -> Rect {
    rect
}

/// An encoder on the face with every gesture of the kit's cell; `pill` writes its value.
#[allow(clippy::too_many_arguments)]
pub(super) fn enc_ui(
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &CulmenInk,
    host: &mut dyn FxHost,
    e: &Enc,
    pill: controls::Pill<'_>,
    disabled: bool,
) -> Rect {
    let (x, y, w, h) = e.cell();
    let r = m.r(x, y, w, h);
    let paint = |b: &mut Brush, _rect: Rect, s: &Style, st: KitState, l: &CellLook<'_>| {
        enc_cell(b, s, st, l, p, m, e, disabled);
    };
    if disabled {
        let mut c = ui.new_child(egui::UiBuilder::new().max_rect(r));
        c.disable();
        bd::knob(&mut c, s, host, e.key, pill, r, e.value, &paint);
    } else {
        bd::knob(ui, s, host, e.key, pill, r, e.value, &paint);
    }
    r
}

/// An encoder's cell as the board draws it: its name in capitals, the LED ring and the
/// encoder, its value in a well.
#[allow(clippy::too_many_arguments)]
fn enc_cell(
    b: &mut Brush,
    s: &Style,
    st: KitState,
    l: &CellLook<'_>,
    p: &CulmenInk,
    m: &Map,
    e: &Enc,
    disabled: bool,
) {
    let Some(kl) = bd::look(l) else {
        return;
    };
    let k = m.k;
    let name = fit_caps(
        b,
        s,
        m,
        11.0,
        p.label,
        e.track,
        Weight::Regular,
        Src::Key(e.label),
        e.cw + 14.0,
    );
    name.put(
        b,
        s,
        m,
        (e.cx, e.top),
        e.cw + 24.0,
        Align2::CENTER_CENTER,
        Src::Key(e.label),
    );
    let (cx, cy) = e.centre();
    let c = m.p(cx, cy);
    let from = if e.bipolar { 0.5 } else { 0.0 };
    encoder(b, m, p, c, e.r, kl.value, from, e.hero);
    if (st.hovered || st.active) && !disabled {
        b.circle_stroke(c, (e.r + 0.5) * k, k, with_alpha(p.acc, 0.6));
    }
    let (wy, wh) = e.well();
    let wr = m.r(cx - e.ww * 0.5, wy, e.ww, wh);
    well(b, m, p, wr);
    let (num, unit) = split(l.value);
    let size = if e.hero { 14.0 } else { 12.5 };
    pair_in(b, s, m, wr, num, unit, size, p.ink, p.dim);
    let ring = (e.r + if e.hero { 12.0 } else { 9.5 }) * k;
    bd::marks(b, c, ring, s, st, l);
    if disabled {
        b.circle(c, (e.r + 10.0) * k, Fill::Solid(with_alpha(p.plate, 0.45)));
    }
}

/// A number in a well that is a control (the kit's cell: dragged up and down, the wheel,
/// typed on a double-click, its menu): drawn as the board's well at board `r`.
#[allow(clippy::too_many_arguments)]
pub(super) fn well_ui(
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    host: &mut dyn FxHost,
    key: &'static str,
    r: (f32, f32, f32, f32),
    pill: controls::Pill<'_>,
    paint: bd::Paint<'_>,
) -> Rect {
    let rect = m.r(r.0, r.1, r.2, r.3);
    bd::knob(ui, s, host, key, pill, rect, whole, paint);
    rect
}

// ---- pills -----------------------------------------------------------------------------

pub(super) fn db_signed(v: f32, b: &mut String) {
    let _ = write!(b, "{} dB", Plus(v));
}

pub(super) fn db1(v: f32, b: &mut String) {
    let _ = write!(b, "{} dB", Signed(v, 1));
}

pub(super) fn db_width(v: f32, b: &mut String) {
    let _ = write!(b, "{:.1} dB", v.abs());
}

pub(super) fn ratio(v: f32, b: &mut String) {
    super::display::write_ratio(v, b);
}

pub(super) fn pct(v: f32, b: &mut String) {
    let _ = write!(b, "{:.0} %", v * 100.0);
}

/// `2.0 ms`, `10 ms`, `200 ms`, `1.20 s`.
pub(super) fn msec(v: f32, b: &mut String) {
    let _ = if v >= 1_000.0 {
        write!(b, "{:.2} s", v / 1_000.0)
    } else if v >= 10.0 {
        write!(b, "{v:.0} ms")
    } else {
        write!(b, "{v:.1} ms")
    };
}

pub(super) fn lufs(v: f32, b: &mut String) {
    let _ = write!(b, "{} LUFS", Signed(v, 1));
}

/// `150 Hz`, `5.0 kHz`.
pub(super) fn hz(v: f32, b: &mut String) {
    let _ = if v >= 1_000.0 {
        write!(b, "{:.1} kHz", v / 1_000.0)
    } else {
        write!(b, "{v:.0} Hz")
    };
}

// ---- the face --------------------------------------------------------------------------

/// The lacquer between the rack ears, the plates of the three modules and the two
/// displays' glass: what changes only with the window and the room.
fn case(b: &mut Brush, m: &Map, p: &CulmenInk) {
    let k = m.k;
    let (w, h) = WINDOW;
    b.rect(
        b.snap_rect(m.r(0.0, 38.0, w, h - 62.0)),
        Fill::V(p.lacq0, p.lacq1),
    );
    // The rack ears, a slot top and bottom on each.
    for x in [0.0, w - 20.0] {
        let r = m.r(x, 38.0, 20.0, h - 62.0);
        // Lit from the left: the gradient runs across the ear.
        let (l, rr) = (p.ear0, p.ear1);
        for i in 0..10 {
            let f = i as f32 / 10.0;
            let strip = Rect::from_min_max(
                pos2(r.left() + r.width() * f, r.top()),
                pos2(r.left() + r.width() * (f + 0.1), r.bottom()),
            );
            b.rect(strip, Fill::Solid(mix(l, rr, f + 0.05)));
        }
        let edge = if x == 0.0 { x + 19.5 } else { x + 0.5 };
        b.vline(
            m.p(edge, 0.0).x,
            r.top(),
            r.bottom(),
            k,
            with_alpha(p.black, 0.5),
        );
        for yy in [38.0 + 34.0, h - 24.0 - 34.0] {
            let slot = m.r(x + 5.0, yy - 9.0, 10.0, 18.0);
            b.rrect(slot, 5.0 * k, Fill::Solid(p.slot));
            b.rrect_stroke(slot, 5.0 * k, 0.6 * k, p.black);
        }
    }
    for pl in [WALL, BANDS, HEAR] {
        plate(b, m, p, pl);
    }
    for g in [LOUD, HIST] {
        let r = m.r(g.0, g.1, g.2, g.3);
        b.rrect(r, 8.0 * k, Fill::Solid(p.vfd));
        b.rrect_stroke(r, 8.0 * k, k, p.edge);
        b.rrect(
            m.r(g.0 + 1.0, g.1 + 1.0, g.2 - 2.0, 26.0),
            7.0 * k,
            Fill::Solid(with_alpha(p.white, 0.025)),
        );
    }
}

/// A module's plate: its shadow, its lacquer, its edge, a light line along its top.
fn plate(b: &mut Brush, m: &Map, p: &CulmenInk, (x, y, w, h): (f32, f32, f32, f32)) {
    let k = m.k;
    b.rrect(
        m.r(x, y + 2.0, w, h),
        6.0 * k,
        Fill::Solid(with_alpha(p.black, p.shade)),
    );
    let r = m.r(x, y, w, h);
    b.rrect(
        r,
        6.0 * k,
        Fill::V(mix(p.plate, p.white, 0.05), mix(p.plate, p.black, 0.06)),
    );
    b.rrect_stroke(r, 6.0 * k, k, p.edge);
    b.hline(
        m.p(x + 6.0, 0.0).x,
        m.p(x + w - 6.0, 0.0).x,
        m.p(0.0, y + 1.0).y,
        0.8 * k,
        with_alpha(p.white, if p.light { 0.6 } else { 0.10 }),
    );
}

/// A module's name engraved at its top left, its printed rule after it (`rule`).
fn plate_name(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &CulmenInk,
    (x, y, w, _): (f32, f32, f32, f32),
    key: &'static str,
    rule: bool,
) -> f32 {
    let words = caps(12.0, p.label, 0.18, Weight::SemiBold);
    let tw = text_w(b, s, m, &words, Src::Key(key));
    words.put(
        b,
        s,
        m,
        (x + 16.0, y + 24.0),
        w - 32.0,
        Align2::LEFT_CENTER,
        Src::Key(key),
    );
    if rule {
        let x0 = x + 16.0 + tw + 12.0;
        b.hline(
            m.p(x0, 0.0).x,
            m.p(x + w - 16.0, 0.0).x,
            m.p(0.0, y + 20.0).y,
            m.k,
            p.rule,
        );
    }
    x + 16.0 + tw
}

/// Everything the face draws and reaches, in `body`.
#[allow(clippy::too_many_arguments)]
pub(super) fn body_ui(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    body: Rect,
    tel: &[f32; 64],
    ms: &MaxSettings,
) {
    let m = Map::window_of(body, WINDOW.0, WINDOW.1);
    let time = ui.input(|i| i.time);
    let s = super::super::modfx::faced(s).scaled(m.k);
    let p = CulmenPal::pick(&CULMEN_ROOMS, &crate::kit::tokens::current());
    st.summit.take(&st.history, st.cols, tel, time);
    with_brush(&ui.painter_at(body), |b| {
        let key = (body, p);
        let face = &mut st.summit;
        if face.baked_for != Some(key) || !b.replay(&face.baked) {
            face.baked = b.record(|b| case(b, &m, &p));
            face.baked_for = Some(key);
        }
        plate_name(b, &s, &m, &p, WALL, "max.card.brickwall", true);
        plate_name(b, &s, &m, &p, BANDS, "max.card.bands", false);
        plate_name(b, &s, &m, &p, HEAR, "fx.max.monitor", true);
    });
    glass::loudness(host, st, ui, &s, &m, &p, ms);
    glass::history(host, st, ui, &s, &m, &p, ms);
    wall(host, ui, &s, &m, &p, ms, &mut st.summit.hits);
    deck::bands(host, st, ui, &s, &m, &p, ms);
    hear(host, ui, &s, &m, &p, &mut st.summit.hits);
}

/// The brickwall's encoders: Drive (the hero), Ceiling, then the row.
const DRIVE: Enc = Enc {
    key: "gain",
    label: "fx.max.gain",
    cx: WALL.0 + 86.0,
    top: WALL.1 + 44.0,
    r: 46.0,
    ww: 96.0,
    cw: 124.0,
    hero: true,
    bipolar: false,
    track: 0.08,
    value: foot::<96, 24, 124>,
};
const CEILING: Enc = Enc {
    key: "ceiling",
    label: "fx.max.ceiling",
    cx: WALL.0 + 218.0,
    top: WALL.1 + 62.0,
    r: 28.0,
    ww: 78.0,
    cw: 86.0,
    hero: false,
    bipolar: false,
    track: 0.08,
    value: foot::<78, 21, 86>,
};

/// A small encoder of a row: 20 points in radius, its well 60 wide, its cell 70.
pub(super) const fn small(key: &'static str, label: &'static str, cx: f32, top: f32) -> Enc {
    Enc {
        key,
        label,
        cx,
        top,
        r: 20.0,
        ww: 60.0,
        cw: 70.0,
        hero: false,
        bipolar: false,
        track: 0.05,
        value: foot::<60, 21, 70>,
    }
}

/// The brickwall: Drive, Ceiling, the character's five keys, then look-ahead, attack,
/// release, the two stages' stereo link under one caption, and the clipper.
fn wall(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &CulmenInk,
    ms: &MaxSettings,
    hits: &mut Hits,
) {
    let (bx, by, bw, _) = WALL;
    let _ = ms;
    hits.drive = enc_ui(ui, s, m, p, host, &DRIVE, &db_signed, false);
    hits.ceiling = enc_ui(ui, s, m, p, host, &CEILING, &db1, false);
    // The character: five lamp keys, one lit.
    with_brush(ui.painter(), |b| {
        caps(11.0, p.label, 0.08, Weight::Regular).put(
            b,
            s,
            m,
            (bx + 318.0, by + 44.0),
            136.0,
            Align2::LEFT_CENTER,
            Src::Key("fx.max.style"),
        );
    });
    const STYLES: [&str; 5] = [
        "lim.style.0",
        "lim.style.1",
        "lim.style.2",
        "lim.style.3",
        "lim.style.4",
    ];
    let now = host.spec().get("style").round() as usize;
    let mut picked = None;
    for (i, key) in STYLES.iter().enumerate() {
        let (r, clicked) = key_ui(
            ui,
            s,
            m,
            p,
            host,
            (bx + 318.0, by + 54.0 + i as f32 * 28.0, 136.0, 24.0),
            Src::Key(key),
            i == now,
            Role::Choice("style"),
            ui.id().with(("culmen-style", i)),
            frame::tr(key),
            frame::tr("fx.max.style_tip"),
        );
        hits.style[i] = r;
        if clicked && i != now {
            picked = Some(i);
        }
    }
    if let Some(i) = picked {
        host.set("style", i as f32, None);
    }
    // The printed rule over the row, and STEREO LINK over its pair with a rule either side.
    let gx = bx + 52.0 + 3.0 * 74.0;
    with_brush(ui.painter(), |b| {
        b.hline(
            m.p(bx + 16.0, 0.0).x,
            m.p(bx + bw - 16.0, 0.0).x,
            m.p(0.0, by + 208.0).y,
            m.k,
            p.rule,
        );
        let words = caps(11.0, p.dim, 0.08, Weight::Regular);
        let hw = text_w(b, s, m, &words, Src::Key("fx.group.link")) * 0.5;
        words.put(
            b,
            s,
            m,
            (gx + 37.0, by + 228.0),
            140.0,
            Align2::CENTER_CENTER,
            Src::Key("fx.group.link"),
        );
        let y = m.p(0.0, by + 224.0).y;
        b.hline(
            m.p(gx - 28.0, 0.0).x,
            m.p(gx + 37.0 - hw - 6.0, 0.0).x,
            y,
            m.k,
            p.rule,
        );
        b.hline(
            m.p(gx + 37.0 + hw + 6.0, 0.0).x,
            m.p(gx + 102.0, 0.0).x,
            y,
            m.k,
            p.rule,
        );
    });
    let row: [(&str, &str, controls::Pill<'_>); 6] = [
        ("look", "fx.max.look", &msec),
        ("lim_att", "fx.max.lim_att", &msec),
        ("lim_rel", "fx.max.lim_rel", &msec),
        ("link_t", "fx.group.fast", &pct),
        ("link_r", "fx.group.slow", &pct),
        ("clip", "fx.max.clip", &pct),
    ];
    for (i, (key, label, pill)) in row.iter().enumerate() {
        // A point under the board's 244: «RÁPIDO»'s accent keeps 0.3 em from STEREO LINK's
        // baseline (check_titles), in both languages alike.
        let e = small(key, label, bx + 52.0 + i as f32 * 74.0, by + 245.0);
        let r = enc_ui(ui, s, m, p, host, &e, *pill, false);
        match i {
            0 => hits.look = r,
            1 => hits.lim_att = r,
            2 => hits.lim_rel = r,
            3 => hits.link_t = r,
            4 => hits.link_r = r,
            _ => hits.clip = r,
        }
    }
}

/// A toggle key of Hear: its parameter, where (board), its word and its help.
type Toggle = (
    &'static str,
    (f32, f32, f32, f32),
    &'static str,
    &'static str,
);
/// A menu of Hear: its parameter, its name, its words per value, how many, its help.
type Menu<'a> = (
    &'static str,
    &'static str,
    &'a dyn Fn(usize) -> String,
    usize,
    &'static str,
);

/// What you hear: Output / 1:1 / Match, Delta, True peak and the DC filter, Dither and its
/// noise shaping — on one grid, 28 points between every item.
fn hear(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &CulmenInk,
    hits: &mut Hits,
) {
    let (ox, oy, ow, _) = HEAR;
    let (kh, step) = (32.0, 60.0);
    let kw3 = (ow - 32.0 - 8.0) / 3.0;
    const MONITOR: [(&str, &str); 3] = [
        ("max.monitor.0", "max.monitor.0_tip"),
        ("max.monitor.1", "max.monitor.1_tip"),
        ("max.monitor.2", "max.monitor.2_tip"),
    ];
    let now = host.spec().get("monitor").round() as usize;
    let mut picked = None;
    for (i, (key, tip)) in MONITOR.iter().enumerate() {
        let (r, clicked) = key_ui(
            ui,
            s,
            m,
            p,
            host,
            (ox + 16.0 + i as f32 * (kw3 + 4.0), oy + 42.0, kw3, kh),
            Src::Key(key),
            i == now,
            Role::Choice("monitor"),
            ui.id().with(("culmen-monitor", i)),
            frame::tr(key),
            frame::tr(tip),
        );
        hits.monitor[i] = r;
        if clicked && i != now {
            picked = Some(i);
        }
    }
    if let Some(i) = picked {
        host.set("monitor", i as f32, None);
    }
    let toggles: [Toggle; 3] = [
        (
            "delta",
            (ox + 16.0, oy + 42.0 + step, ow - 32.0, kh),
            "face.culmen.delta",
            "fx.max.delta_tip",
        ),
        (
            "tp",
            (ox + 16.0, oy + 42.0 + 2.0 * step, (ow - 36.0) * 0.5, kh),
            "fx.max.tp",
            "fx.max.tp_tip",
        ),
        (
            "dc",
            (
                ox + 20.0 + (ow - 36.0) * 0.5,
                oy + 42.0 + 2.0 * step,
                (ow - 36.0) * 0.5,
                kh,
            ),
            "fx.max.dc",
            "fx.max.dc_tip",
        ),
    ];
    for (key, r, word, tip) in toggles {
        let on = host.spec().get(key) >= 0.5;
        let name = host
            .spec()
            .param(key)
            .map_or("", |i| frame::tr(i.label_key));
        let (rect, clicked) = key_ui(
            ui,
            s,
            m,
            p,
            host,
            r,
            Src::Key(word),
            on,
            Role::Toggle(key),
            ui.id().with(("culmen-toggle", key)),
            name,
            frame::tr(tip),
        );
        match key {
            "delta" => hits.delta = rect,
            "tp" => hits.tp = rect,
            _ => hits.dc = rect,
        }
        if clicked {
            host.set(key, if on { 0.0 } else { 1.0 }, None);
        }
    }
    // Dither and its noise shaping: capitals over a menu each.
    let dither = |i: usize| match cantus_dsp::culmen::dither_bits(i) {
        0 => crate::i18n::t("export.off"),
        bits => crate::i18n::tf("export.bits", &[("n", &bits)]),
    };
    const SHAPES: [&str; 3] = ["lim.shape.0", "lim.shape.1", "lim.shape.2"];
    let shape = |i: usize| crate::i18n::t(SHAPES[i.min(2)]);
    let menus: [Menu<'_>; 2] = [
        ("dither", "fx.max.dither", &dither, 6, "fx.max.dither_tip"),
        ("shape", "fx.max.shape", &shape, 3, "face.culmen.shape_tip"),
    ];
    for (j, (key, label, words, count, tip)) in menus.into_iter().enumerate() {
        let top = oy + 222.0 + j as f32 * 70.0;
        with_brush(ui.painter(), |b| {
            caps(11.0, p.label, 0.08, Weight::Regular).put(
                b,
                s,
                m,
                (ox + 16.0, top + 8.0),
                ow - 32.0,
                Align2::LEFT_CENTER,
                Src::Key(label),
            );
        });
        let r = choice_menu(
            ui,
            s,
            m,
            p,
            host,
            (ox + 16.0, top + 14.0, ow - 32.0, 28.0),
            key,
            words,
            count,
            tip,
        );
        if j == 0 {
            hits.dither = r;
        } else {
            hits.shape = r;
        }
    }
}
