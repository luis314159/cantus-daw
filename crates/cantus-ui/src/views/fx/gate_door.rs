//! Porta as **the door** (round 51, ADR 0190's way; the approved board
//! `docs/round51/faces3/porta-A.png`, «La puerta», with `porta-A-transfer.png`,
//! `porta-A-keyfilter.png` and `porta-A-notes.png`): one liquid-crystal glass, the hero, with
//! three lanes on one clock — the gain the door gives hanging from the top, the key's level
//! with the open line (solid), the close line (dashed) and the hysteresis between them, the
//! door's phase at the foot — and the transfer and the key's filters as its other two views
//! (`gate_lcd.rs`). Beside the glass the door's two lamps, green OPEN and amber SHUT, over a
//! lit gain meter. Below, four raised mahogany panels: Style (a stepped rotary and what it
//! does, then what opens the door on a bat toggle), the door (Threshold and Range the heroes,
//! Hysteresis, Ratio, Knee), Time and the Key (its source, what you hear, its two filters and
//! their slope) — which, played by notes, becomes the Notes panel (the track, Velocity).
//!
//! Its skin is the unit's (ADR 0074's sheet): a mahogany door in a wooden case, an LCD, soft
//! rubber knobs, a bat toggle, engraved names. The wood and the knobs are the unit's in every
//! theme (`skin::boards`'s three rooms); the glass stays an LCD, dimmer at night.
//!
//! Everything it shows is the unit's: the parameters, and the telemetry's history, level,
//! gain and phase (and, played by notes, the note-ons and their velocities). It moves only
//! with the unit's blocks; silent, it holds and asks for no frame (ADR 0106).

use super::super::board::{self as bd, Map, Words};
use super::super::controls;
use super::super::frame;
use super::super::host::{FxHost, KeySource, KeyTarget};
use super::lcd;
use crate::kit::board as part;
use crate::kit::brush::Baked;
use crate::kit::cell::CellLook;
use crate::kit::color::{mix, with_alpha};
use crate::kit::hint::{self, Caps};
use crate::kit::menu::Item;
use crate::kit::skin::boards::{PortaInk, PortaPal, PORTA_ROOMS};
use crate::kit::skin::Weight;
use crate::kit::text::Src;
use crate::kit::{with_brush, Brush, Fill, State, Style};
use cantus_core::{Command, TrackId};
use cantus_dsp::porta::{GateSettings, Mode, Phase};
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect, Sense, Vec2};
use std::fmt::Write as _;

/// The deck's panels on the board (x, y, w, h).
const DECK_Y: f32 = 334.0;
const DECK_H: f32 = 274.0;
const STYLE_P: (f32, f32) = (14.0, 206.0);
const DOOR_P: (f32, f32) = (228.0, 350.0);
const TIME_P: (f32, f32) = (586.0, 206.0);
const KEY_P: (f32, f32) = (800.0, 186.0);
/// The pilots' panel (x, y, w, h).
const PILOTS: (f32, f32, f32, f32) = (920.0, 46.0, 66.0, 278.0);
/// The small knobs' radius: 44 points across (the board's pass 6).
const SMALL_R: f32 = 22.0;
/// How far a word stands inside its panel's inner moulding: the door's wells' margin.
const FIELD_PAD: f32 = 7.0;

/// The span a panel's words may take (board x), for the deck's panel holding `x`: its
/// inner moulding (5 points in) less [`FIELD_PAD`] each side.
fn field_of(x: f32) -> (f32, f32) {
    [STYLE_P, DOOR_P, TIME_P, KEY_P]
        .into_iter()
        .find(|&(px, pw)| (px..=px + pw).contains(&x))
        .map_or((f32::NEG_INFINITY, f32::INFINITY), |(px, pw)| {
            (px + 5.0 + FIELD_PAD, px + pw - 5.0 - FIELD_PAD)
        })
}

/// How long the glass may wait for the next sounding column before the face rests.
const STALE_S: f64 = 0.25;

/// What the glass shows.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub enum View {
    /// The history: gain, key (or notes) and phase on one clock.
    #[default]
    Level,
    /// What comes out for what goes in.
    Transfer,
    /// What the detector hears.
    KeyFilter,
}

/// Where each control was drawn last frame (tests point at them).
#[derive(Copy, Clone, Debug)]
pub struct Hits {
    pub thr: Rect,
    pub range: Rect,
    pub hyst: Rect,
    pub ratio: Rect,
    pub knee: Rect,
    pub att: Rect,
    pub hold: Rect,
    pub rel: Rect,
    pub look: Rect,
    pub hpf: Rect,
    pub lpf: Rect,
    pub vel: Rect,
    /// The style rotary's knob, and its six words.
    pub style: Rect,
    pub styles: [Rect; 6],
    /// Level, Notes: the bat's words; and its nut.
    pub trig: [Rect; 2],
    pub trig_nut: Rect,
    /// The key's source, or (played by notes) the track's.
    pub source: Rect,
    /// Gate, Key, Removed.
    pub hear: [Rect; 3],
    /// 12, 24, 48.
    pub slope: [Rect; 3],
    /// The glass's tabs: Level, Transfer, Key filter.
    pub tabs: [Rect; 3],
    pub learn: Rect,
    pub hits_key: Rect,
    pub to_clip: Rect,
    /// The glass, and its plot (the lanes' width).
    pub glass: Rect,
    pub plot: Rect,
    /// The lamps and the gain meter.
    pub pilots: Rect,
}

impl Default for Hits {
    fn default() -> Self {
        let n = Rect::NOTHING;
        Hits {
            thr: n,
            range: n,
            hyst: n,
            ratio: n,
            knee: n,
            att: n,
            hold: n,
            rel: n,
            look: n,
            hpf: n,
            lpf: n,
            vel: n,
            style: n,
            styles: [n; 6],
            trig: [n; 2],
            trig_nut: n,
            source: n,
            hear: [n; 3],
            slope: [n; 3],
            tabs: [n; 3],
            learn: n,
            hits_key: n,
            to_clip: n,
            glass: n,
            plot: n,
            pilots: n,
        }
    }
}

/// What the face shows now (tests read it).
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct Now {
    /// The door's openness the lamps and the meter show, 0 shut … 1 open.
    pub open: f32,
    /// The gain meter's lit segments (of ten).
    pub lit: usize,
    /// The columns the glass draws, and how many of the newest silent ones it left out.
    pub columns: usize,
    pub held_back: usize,
    /// Played by notes: the notes drawn (bars) and the stems' velocities, newest last.
    pub bars: usize,
    pub stems: usize,
    pub last_velocity: Option<u8>,
}

/// What the face remembers between frames.
#[derive(Debug, Default)]
pub struct Face {
    pub view: View,
    pub hits: Hits,
    pub now: Now,
    /// The glass's state: what is dragged, its pictures.
    pub glass: lcd::Glass,
    /// The wood and the panels as drawn, and what they were drawn for.
    baked: Baked,
    baked_for: Option<(Rect, PortaInk, bool)>,
    /// The style's two lines, per style and language.
    words: Option<(usize, crate::i18n::Locale, String, String)>,
    /// The telemetry's column count last frame, and when a sounding column last came.
    seq: f32,
    moved_at: Option<f64>,
    /// The first column taken while played by notes (the hits since are note-ons), and
    /// whether it was played by notes last frame.
    pub notes_since: Option<u64>,
    was_midi: Option<bool>,
}

impl Face {
    /// The glass moves (sound comes through) or something is dragged: frames wanted.
    pub fn live(&self) -> bool {
        self.moved_at.is_some() || self.glass.dragging()
    }

    /// Note this frame's telemetry at `now` (seconds): a new column that carries sound
    /// keeps the face live; silent, it rests.
    fn heard(&mut self, t: &[f32; 64], sounding: bool, now: f64) {
        let seq = t[cantus_dsp::porta::telemetry::SEQ];
        if seq != self.seq && sounding {
            self.moved_at = Some(now);
        } else if self.moved_at.is_some_and(|w| now - w > STALE_S || now < w) {
            self.moved_at = None;
        }
        self.seq = seq;
    }
}

/// Whether a column draws anything on the glass: sound in or a key above its floor
/// (−72 dB: under it the lanes are flat), or the door not at rest.
pub(super) fn sounds(c: &cantus_dsp::porta::Column) -> bool {
    c.input_db > -72.0 || c.key_db > -72.0 || c.phase != Phase::Closed
}

/// Words in the board's sans at `size`, `weight`.
pub(super) fn sans(size: f32, color: Color32, weight: Weight) -> Words {
    Words::new(size, color).weight(weight)
}

/// A label as the board engraves it: semi-bold capitals, `track` of the size apart.
pub(super) fn caps(size: f32, color: Color32, track: f32) -> Words {
    Words::new(size, color).strong().caps(size * track)
}

/// Capitals that fit `avail` board points (a language's longer word): the board's
/// tracking; else half of it; else none; else a half point smaller (never under 11).
#[allow(clippy::too_many_arguments)]
pub(super) fn fit_caps(
    b: &Brush,
    s: &Style,
    m: &Map,
    size: f32,
    color: Color32,
    track: f32,
    src: Src<'_>,
    avail: f32,
) -> Words {
    for t in [track, track * 0.5] {
        let w = caps(size, color, t);
        if text_w(b, s, m, &w, src) <= avail {
            return w;
        }
    }
    let w = caps(size, color, 0.0);
    if text_w(b, s, m, &w, src) <= avail || size <= 11.0 {
        return w;
    }
    caps((size - 0.5).max(11.0), color, 0.0)
}

/// The board's mono at `size`.
pub(super) fn mono(size: f32, color: Color32) -> Words {
    Words::new(size, color).mono()
}

/// The board's mono at 600, `size`: IBM Plex Mono SemiBold.
pub(super) fn mono_semi(size: f32, color: Color32) -> Words {
    Words::new(size, color).mono_semibold()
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

/// `key`'s words with each `{}` filled by the next of `args`, into `buf`.
pub(super) fn fill(buf: &mut String, key: &'static str, args: &[&dyn std::fmt::Display]) {
    buf.clear();
    let mut rest = frame::tr(key);
    for a in args {
        match rest.split_once("{}") {
            Some((head, tail)) => {
                buf.push_str(head);
                let _ = write!(buf, "{a}");
                rest = tail;
            }
            None => break,
        }
    }
    buf.push_str(rest);
}

/// A number with a true minus.
pub(super) struct Signed(pub f32, pub usize);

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

/// Night's share in `p`'s room: none in Slate and Paper, whole in Night.
pub(super) fn night(p: &PortaInk) -> f32 {
    ((p.shade - 0.5) / 0.1).clamp(0.0, 1.0)
}

/// The mahogany (`Material::Wood`): its ground and long, gently waving grain lines, the
/// board's (a fixed seed, so the grain never moves).
fn wood(b: &mut Brush, m: &Map, p: &PortaInk) {
    let (x, y, w, h) = (0.0, 38.0, 1000.0, 578.0);
    b.rect(b.snap_rect(m.r(x, y, w, h)), Fill::Solid(p.wood0));
    let mut seed = 5u32;
    let mut rnd = move |lo: f32, hi: f32| {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        lo + (hi - lo) * (seed as f32 / u32::MAX as f32)
    };
    let mut pts = [Pos2::ZERO; 52];
    for i in 0..(h / 3.0) as usize {
        let yy = y + rnd(0.0, h);
        let (amp, ph, per) = (rnd(1.0, 4.0), rnd(0.0, 6.3), rnd(160.0, 420.0));
        let width = rnd(0.6, 1.6);
        let alpha = rnd(0.35, 0.8);
        for (j, q) in pts.iter_mut().enumerate() {
            let xx = x + j as f32 * 20.0;
            *q = m.p(xx, yy + amp * cantus_dsp::math::sin(ph + xx / per * 6.3));
        }
        let c = if i % 2 == 1 { p.wood1 } else { p.wood2 };
        b.polyline(&pts, width * m.k, with_alpha(c, alpha));
    }
}

/// A raised door panel: the moulding's shadow and lit edge, the field inside.
fn door_panel(b: &mut Brush, m: &Map, p: &PortaInk, (x, y, w, h): (f32, f32, f32, f32)) {
    let k = m.k;
    b.rrect(
        m.r(x, y + 2.0, w, h),
        5.0 * k,
        Fill::Solid(with_alpha(p.black, p.shade)),
    );
    let r = m.r(x, y, w, h);
    b.rrect(r, 5.0 * k, Fill::V(p.panel0, p.panel1));
    b.rrect_stroke(r, 5.0 * k, 1.2 * k, p.mould);
    b.rrect_stroke(
        m.r(x + 5.0, y + 5.0, w - 10.0, h - 10.0),
        3.0 * k,
        k,
        with_alpha(p.mould, 0.8),
    );
    b.hline(
        m.p(x + 6.0, 0.0).x,
        m.p(x + w - 6.0, 0.0).x,
        m.p(0.0, y + 6.2).y,
        0.8 * k,
        with_alpha(p.mould_hi, 0.7),
    );
    b.vline(
        m.p(x + 6.2, 0.0).x,
        m.p(0.0, y + 6.0).y,
        m.p(0.0, y + h - 6.0).y,
        0.8 * k,
        with_alpha(p.mould_hi, 0.5),
    );
}

/// A panel's engraved name at baseline `y + 4`, centred in `x … x + w`, a rule either side.
#[allow(clippy::too_many_arguments)]
fn engraved(b: &mut Brush, s: &Style, m: &Map, p: &PortaInk, x: f32, y: f32, w: f32, key: &str) {
    let words = caps(12.0, p.engrave, 0.16);
    let tw = text_w(b, s, m, &words, Src::Key(key));
    let cx = x + w * 0.5;
    words.put(
        b,
        s,
        m,
        (cx, y + 4.0),
        w,
        Align2::CENTER_CENTER,
        Src::Key(key),
    );
    let yy = b.snap_mid(m.p(0.0, y).y);
    b.hline(
        m.p(x, 0.0).x,
        m.p(cx - tw * 0.5 - 10.0, 0.0).x,
        yy,
        m.k,
        p.rule,
    );
    b.hline(
        m.p(cx + tw * 0.5 + 10.0, 0.0).x,
        m.p(x + w, 0.0).x,
        yy,
        m.k,
        p.rule,
    );
}

/// The case, the panels and the glass's bezel: what does not move.
fn case(b: &mut Brush, s: &Style, m: &Map, p: &PortaInk, notes: bool) {
    wood(b, m, p);
    lcd::bezel(b, m, p);
    door_panel(b, m, p, PILOTS);
    let panel = |(x, w): (f32, f32)| (x, DECK_Y, w, DECK_H);
    let title_y = DECK_Y + 27.0;
    let titles: [((f32, f32), &str); 4] = [
        (STYLE_P, "face.porta.style"),
        (DOOR_P, "face.porta.door"),
        (TIME_P, "face.porta.time"),
        (
            KEY_P,
            if notes {
                "face.porta.notes"
            } else {
                "face.porta.key"
            },
        ),
    ];
    for (pl, key) in titles {
        door_panel(b, m, p, panel(pl));
        engraved(b, s, m, p, pl.0 + 14.0, title_y, pl.1 - 28.0, key);
    }
    // Style's rule over what opens the door.
    let yy = b.snap_mid(m.p(0.0, DECK_Y + 182.0).y);
    b.hline(m.p(34.0, 0.0).x, m.p(200.0, 0.0).x, yy, m.k, p.rule);
}

/// A soft rubber knob (`KnobShape::Soft`) as the board draws it, at board centre `c` and
/// radius `r`: `ticks` printed marks (the ends longer, some named by `marks`), the value's
/// arc from `from` in the pilot's green, the matte body, the satin rim that stands it off the
/// mahogany, the cream pointer.
#[allow(clippy::too_many_arguments)]
pub(super) fn soft(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &PortaInk,
    (cx, cy): (f32, f32),
    r: f32,
    v: f32,
    from: Option<f32>,
    ticks: usize,
    marks: &[(usize, &str)],
) {
    let k = m.k;
    let c = m.p(cx, cy);
    for i in 0..ticks {
        let a = part::ang(i as f32 / (ticks - 1).max(1) as f32);
        let end = i == 0 || i + 1 == ticks;
        b.segment(
            part::at(c, (r + 5.0) * k, a),
            part::at(c, (r + if end { 10.0 } else { 8.0 }) * k, a),
            1.1 * k,
            p.dim,
            false,
        );
        if let Some((_, word)) = marks.iter().find(|(j, _)| *j == i) {
            let words = mono(11.0, p.dim);
            let hw = text_w(b, s, m, &words, Src::Str(word)) * 0.5;
            let (sn, cs) = cantus_dsp::math::sin_cos(a);
            let rr = r + 15.0 + cs.abs() * hw + sn.abs() * 5.0;
            words.put(
                b,
                s,
                m,
                (cx + rr * cs, cy + rr * sn + 4.0),
                hw * 2.0 + 8.0,
                Align2::CENTER_CENTER,
                Src::Str(word),
            );
        }
    }
    if let Some(from) = from.filter(|f| (v - f).abs() > 1e-3) {
        b.arc(
            c,
            (r + 2.6) * k,
            part::ang(v.min(from)),
            part::ang(v.max(from)),
            2.6 * k,
            p.acc,
            true,
        );
    }
    let rs = r * k;
    part::round_shadow(b, c, rs, 1.5 * k, p.black, 0.55);
    b.circle(
        c,
        rs,
        Fill::V(mix(p.rubber, p.white, 0.14), mix(p.rubber, p.black, 0.35)),
    );
    b.circle_stroke(c, rs - 0.7 * k, 1.4 * k, p.rim);
    // The dome: a soft light up and left.
    let dome = rs * 0.78;
    let spot = c + vec2(-0.156 * rs, -0.312 * rs);
    let (hi, lo) = (mix(p.rubber, p.white, 0.12), p.rubber);
    shaded_disc(b, c, dome, |q| {
        mix(hi, lo, (q.distance(spot) / (1.4 * rs)).clamp(0.0, 1.0))
    });
    let a = part::ang(v);
    b.segment(
        part::at(c, rs * 0.30, a),
        part::at(c, rs * 0.88, a),
        (rs * 0.08).max(2.0 * k),
        p.pointer,
        true,
    );
}

/// A disc round `c`, radius `r`, each vertex coloured by `at` (a radial laid as geometry: the
/// GPU and the CPU renderer blend it alike).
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

/// A readout in its well (screen `well`): the number in the mono, its unit set apart in a
/// dim ink; the pair centred, or from `left` (board points in from the well's left).
#[allow(clippy::too_many_arguments)]
pub(super) fn readout(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &PortaInk,
    well: Rect,
    text: &str,
    left: Option<f32>,
) {
    let (num, unit) = bd::split(text);
    let value = mono(12.5, p.ink);
    let units = sans(11.0, p.dim, Weight::Regular);
    let vw = text_w(b, s, m, &value, Src::Str(num)) * m.k;
    let uw = if unit.is_empty() {
        0.0
    } else {
        text_w(b, s, m, &units, Src::Str(unit)) * m.k + 4.0 * m.k
    };
    let x0 = match left {
        Some(l) => well.left() + l * m.k,
        None => well.center().x - (vw + uw) * 0.5,
    };
    let band = |x: f32, w: f32| {
        Rect::from_min_max(pos2(x, well.top()), pos2(x + w + 2.0 * m.k, well.bottom()))
    };
    value.put_in(b, s, m.tk, band(x0, vw), egui::Align::Min, Src::Str(num));
    if !unit.is_empty() {
        units.put_in(
            b,
            s,
            m.tk,
            band(x0 + vw + 4.0 * m.k, uw),
            egui::Align::Min,
            Src::Str(unit),
        );
    }
}

/// How open the door is now, 0 shut … 1 open: the gain the telemetry sends against the
/// swing (Upward: the boost is the opening).
pub(super) fn openness(gs: &GateSettings, t: &[f32; 64]) -> f32 {
    use cantus_dsp::porta::telemetry::{GAIN, SAMPLE_RATE};
    if t[SAMPLE_RATE] <= 0.0 {
        return 0.0;
    }
    let g = t[GAIN];
    let swing = gs.swing_db().max(1.0);
    match gs.style.spec().mode {
        Mode::Up => (g / swing).clamp(0.0, 1.0),
        _ => (1.0 + g / swing).clamp(0.0, 1.0),
    }
}

/// A pilot lamp in its chrome bezel at board `(cx, cy)`, radius `r`, lit by `lit`; its word
/// under it.
#[allow(clippy::too_many_arguments)]
fn lamp(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &PortaInk,
    (cx, cy): (f32, f32),
    r: f32,
    hue: Color32,
    lit: f32,
    key: &str,
) {
    let k = m.k;
    let c = m.p(cx, cy);
    let rs = r * k;
    b.circle(c, rs + 3.5 * k, Fill::V(p.chrome_hi, p.chrome_lo));
    b.circle(c, rs + k, Fill::Solid(p.lamp_hole));
    if lit > 0.0 {
        // The glow over the bezel: the light recipe's rings, stronger at night.
        let a = (0.5 + 0.2 * night(p)) * lit;
        b.radial(
            Rect::from_center_size(c, Vec2::splat(rs * 5.0)),
            c,
            Vec2::splat(rs * 2.4),
            &[(0.0, with_alpha(hue, a)), (1.0, with_alpha(hue, 0.0))],
            12,
        );
    }
    // The jewel: a hot spot up and left, the hue, its deep edge (the board's radial).
    let spot = c + vec2(-0.2 * rs, -0.3 * rs);
    let (d0, d1) = (mix(hue, p.black, 0.45), mix(hue, p.black, 0.8));
    let deep = mix(hue, p.black, 0.35);
    shaded_disc(b, c, rs, |q| {
        let f = (q.distance(spot) / rs).clamp(0.0, 1.0);
        let dark = mix(d0, d1, f);
        let on = if f < 0.35 {
            mix(p.white, hue, f / 0.35)
        } else {
            mix(hue, deep, (f - 0.35) / 0.65)
        };
        mix(dark, on, lit)
    });
    let word = if lit >= 0.5 { p.label } else { p.dim };
    fit_caps(b, s, m, 11.5, word, 0.14, Src::Key(key), 54.0).put(
        b,
        s,
        m,
        (cx, cy + r + 20.0),
        60.0,
        Align2::CENTER_CENTER,
        Src::Key(key),
    );
}

/// The door's two lamps over its gain meter: what the door lets through now.
fn pilots(
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &PortaInk,
    gs: &GateSettings,
    t: &[f32; 64],
    face: &mut Face,
) {
    let k = m.k;
    let (x, y, w, h) = PILOTS;
    let cx = x + w * 0.5;
    let open = openness(gs, t);
    let lit = (open * 10.0).round() as usize;
    face.now.open = open;
    face.now.lit = lit;
    let up = gs.style.spec().mode == Mode::Up;
    let swing = if gs.infinite_range() && !up {
        "\u{221e}".to_string()
    } else {
        format!("{:.0}", gs.swing_db())
    };
    with_brush(ui.painter(), |b| {
        lamp(
            b,
            s,
            m,
            p,
            (cx, y + 34.0),
            12.0,
            p.green,
            open,
            "face.porta.open",
        );
        lamp(
            b,
            s,
            m,
            p,
            (cx, y + 104.0),
            12.0,
            p.amber,
            1.0 - open,
            "face.porta.shut",
        );
        let (my0, my1) = (y + 170.0, y + h - 30.0);
        let (top, foot) = if up {
            (format!("+{swing}"), "0".to_string())
        } else {
            ("0".to_string(), format!("\u{2212}{swing}"))
        };
        let scale = mono(11.0, p.dim);
        scale.put(
            b,
            s,
            m,
            (cx, my0 - 8.0),
            w,
            Align2::CENTER_CENTER,
            Src::Str(&top),
        );
        scale.put(
            b,
            s,
            m,
            (cx, my1 + 15.0),
            w,
            Align2::CENTER_CENTER,
            Src::Str(&foot),
        );
        part::well(
            b,
            m.r(cx - 10.0, my0, 20.0, my1 - my0),
            3.0 * k,
            p.well,
            p.well_edge,
            p.white,
            k,
        );
        let sh = (my1 - my0 - 6.0) / 10.0;
        for i in 0..10 {
            let on = i >= 10 - lit;
            let a = if on { 0.95 - 0.04 * i as f32 } else { 0.10 };
            b.rrect(
                m.r(cx - 6.5, my0 + 3.0 + i as f32 * sh + 1.0, 13.0, sh - 2.0),
                k,
                Fill::Solid(with_alpha(p.green, a)),
            );
        }
    });
    let r = m.r(x, y, w, h);
    face.hits.pilots = r;
    if ui.rect_contains_pointer(r) {
        hint::set_text(
            ui.ctx(),
            frame::tr("face.porta.pilots"),
            frame::tr("face.porta.pilots_tip"),
            Caps::NONE,
        );
    }
}

/// Everything the face draws and reaches, in `body`.
#[allow(clippy::too_many_arguments)]
pub(super) fn body_ui(
    host: &mut dyn FxHost,
    st: &mut super::State,
    ui: &mut egui::Ui,
    s: &Style,
    body: Rect,
    t: &[f32; 64],
    sr: f32,
) {
    let m = Map::window(body);
    let time = ui.input(|i| i.time);
    let s = super::super::modfx::faced(s).scaled(m.k);
    let p = PortaPal::pick(&PORTA_ROOMS, &crate::kit::tokens::current());
    let gs = cantus_engine::fx::gate::settings(host.spec());
    let notes = gs.midi;
    // The hits since the door was played by notes are its note-ons: from the switch on, or
    // (opened that way) the whole history's.
    st.door.notes_since = match (st.door.was_midi, notes) {
        (_, false) => None,
        (Some(false), true) => Some(st.cols),
        (None, true) => Some(st.cols.saturating_sub(st.history.len() as u64)),
        (Some(true), true) => st.door.notes_since,
    };
    st.door.was_midi = Some(notes);
    let sounding = st.history.back().is_some_and(|c| sounds(&c.c));
    st.door.heard(t, sounding, time);
    with_brush(&ui.painter_at(body), |b| {
        let key = (body, p, notes);
        let face = &mut st.door;
        if face.baked_for != Some(key) || !b.replay(&face.baked) {
            face.baked = b.record(|b| case(b, &s, &m, &p, notes));
            face.baked_for = Some(key);
        }
    });
    with_brush(&ui.painter_at(body), |b| {
        let title_y = DECK_Y + 27.0;
        for ((x, w), key) in [
            (STYLE_P, "face.porta.style"),
            (DOOR_P, "face.porta.door"),
            (TIME_P, "face.porta.time"),
            (
                KEY_P,
                if notes {
                    "face.porta.notes"
                } else {
                    "face.porta.key"
                },
            ),
        ] {
            engraved(b, &s, &m, &p, x + 14.0, title_y, w - 28.0, key);
        }
    });
    lcd::glass_ui(host, st, ui, &s, &m, &p, &gs, t, sr);
    pilots(ui, &s, &m, &p, &gs, t, &mut st.door);
    style_panel(host, st, ui, &s, &m, &p, &gs);
    knobs(host, ui, &s, &m, &p, notes, &mut st.door.hits);
    if notes {
        notes_panel(host, ui, &s, &m, &p, &mut st.door);
    } else {
        key_panel(host, st, ui, &s, &m, &p, &gs);
    }
}

/// A knob on the face: its parameter, its name, where it sits and how big, its printed
/// scale, its well.
#[derive(Copy, Clone)]
struct Knob {
    key: &'static str,
    /// Its name's key.
    label: &'static str,
    c: (f32, f32),
    r: f32,
    /// A column cell (its name above, its well below), or an inline one (the knob at the
    /// left, its name over its well at the right).
    inline: bool,
    ticks: usize,
    marks: &'static [(usize, &'static str)],
    from: Option<f32>,
    /// The cell on the board (x, y, w, h): what it reaches and paints in.
    cell: (f32, f32, f32, f32),
    value: fn(Rect, &Style) -> Rect,
}

/// A column cell's well: `W` × 22 at the foot of a cell `CW` wide.
fn col_well<const W: u32, const CW: u32>(rect: Rect, _s: &Style) -> Rect {
    let kk = rect.width() / CW as f32;
    Rect::from_min_size(
        pos2(
            rect.center().x - W as f32 * 0.5 * kk,
            rect.bottom() - 22.0 * kk,
        ),
        vec2(W as f32, 22.0) * kk,
    )
}

/// An inline cell's well: 70 × 21 at the right of a cell 126 wide.
fn inline_well(rect: Rect, _s: &Style) -> Rect {
    let kk = rect.width() / 126.0;
    Rect::from_min_size(rect.min + vec2(56.0, 23.0) * kk, vec2(70.0, 21.0) * kk)
}

/// A column knob centred at `cx` whose name sits on `top + 11`, its centre `gap` under the
/// top plus its radius, its well (`value`) 11 under it, its cell `cw` wide.
#[allow(clippy::too_many_arguments)]
fn column(
    key: &'static str,
    label: &'static str,
    cx: f32,
    top: f32,
    r: f32,
    gap: f32,
    cw: f32,
    value: fn(Rect, &Style) -> Rect,
) -> Knob {
    let cy = top + gap + r;
    let bottom = cy + r + 11.0 + 22.0;
    Knob {
        key,
        label,
        c: (cx, cy),
        r,
        inline: false,
        ticks: 11,
        marks: &[],
        from: Some(0.0),
        cell: (cx - cw * 0.5, top - 2.0, cw, bottom - top + 2.0),
        value,
    }
}

/// An inline knob whose cell starts at `x`, centred on `cy`.
fn inline(key: &'static str, label: &'static str, x: f32, cy: f32) -> Knob {
    Knob {
        key,
        label,
        c: (x + SMALL_R, cy),
        r: SMALL_R,
        inline: true,
        ticks: 0,
        marks: &[],
        from: Some(0.0),
        cell: (x, cy - 24.0, 126.0, 48.0),
        value: inline_well,
    }
}

const THR_MARKS: [(usize, &str); 2] = [(0, "\u{2212}80"), (10, "0")];

fn thr_pill(v: f32, b: &mut String) {
    let _ = write!(b, "{} dB", Signed(v, 1));
}

fn db1(v: f32, b: &mut String) {
    let _ = write!(b, "{} dB", Signed(v, 1));
}

fn ms0(v: f32, b: &mut String) {
    let _ = write!(b, "{v:.0} ms");
}

/// The face's knobs, each with every gesture of the kit's cell: the door's five, the
/// times, and the key's filters — or, played by notes, Velocity.
fn knobs(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &PortaInk,
    notes: bool,
    hits: &mut Hits,
) {
    let y = DECK_Y;
    // The inline column: the board's x 440, 3 points left so the longer names (Spanish
    // «TRANSICIÓN») keep the board's 11.5 points within their wells' width.
    const INLINE_X: f32 = 437.0;
    let mut thr = column(
        "thr",
        "fx.gate.thr",
        290.0,
        y + 52.0,
        41.0,
        28.0,
        106.0,
        col_well::<92, 106>,
    );
    thr.marks = &THR_MARKS;
    thr.from = Some(0.5);
    let range = column(
        "range",
        "fx.gate.range",
        388.0,
        y + 62.0,
        31.0,
        26.0,
        92.0,
        col_well::<78, 92>,
    );
    let time = |key, label, i: usize| {
        column(
            key,
            label,
            TIME_P.0 + 52.0 + (i % 2) as f32 * 102.0,
            y + 40.0 + (i / 2) as f32 * 114.0,
            SMALL_R,
            24.0,
            100.0,
            col_well::<72, 100>,
        )
    };
    let mut all: Vec<Knob> = vec![
        thr,
        range,
        inline("hyst", "fx.gate.hyst", INLINE_X, y + 78.0),
        inline("ratio", "fx.gate.ratio", INLINE_X, y + 142.0),
        inline("knee", "fx.gate.knee", INLINE_X, y + 206.0),
        time("att", "fx.gate.att", 0),
        time("hold", "fx.gate.hold", 1),
        time("rel", "fx.gate.rel", 2),
        time("look", "fx.gate.look", 3),
    ];
    if notes {
        all.push(column(
            "vel",
            "fx.gate.vel",
            893.0,
            y + 100.0,
            24.0,
            24.0,
            100.0,
            col_well::<80, 100>,
        ));
        hits.hpf = Rect::NOTHING;
        hits.lpf = Rect::NOTHING;
    } else {
        all.push(column(
            "hpf",
            "gate.hp",
            848.0,
            y + 130.0,
            SMALL_R,
            24.0,
            86.0,
            col_well::<72, 86>,
        ));
        let mut lp = column(
            "lpf",
            "gate.lp",
            938.0,
            y + 130.0,
            SMALL_R,
            24.0,
            86.0,
            col_well::<72, 86>,
        );
        lp.from = Some(1.0);
        all.push(lp);
        hits.vel = Rect::NOTHING;
    }
    for kn in &all {
        let r = m.r(kn.cell.0, kn.cell.1, kn.cell.2, kn.cell.3);
        match kn.key {
            "thr" => hits.thr = r,
            "range" => hits.range = r,
            "hyst" => hits.hyst = r,
            "ratio" => hits.ratio = r,
            "knee" => hits.knee = r,
            "att" => hits.att = r,
            "hold" => hits.hold = r,
            "rel" => hits.rel = r,
            "look" => hits.look = r,
            "hpf" => hits.hpf = r,
            "lpf" => hits.lpf = r,
            _ => hits.vel = r,
        }
        let pill: controls::Pill<'_> = match kn.key {
            "thr" => &thr_pill,
            "range" => &super::range_pill,
            "ratio" => &super::ratio_pill,
            "att" => &super::att_pill,
            "hold" => &ms0,
            "look" => &super::look_pill,
            "hpf" => &super::hpf_pill,
            "lpf" => &super::lpf_pill,
            "rel" => &|v: f32, b: &mut String| controls::write_readout(v, "ms", b),
            _ => &db1,
        };
        let paint = |b: &mut Brush, rect: Rect, s: &Style, st: State, l: &CellLook<'_>| {
            cell(b, rect, s, st, l, p, m, kn);
        };
        bd::knob(ui, s, host, kn.key, pill, r, kn.value, &paint);
    }
}

/// A knob's cell as the board draws it: its name, the soft knob, its readout in a well.
#[allow(clippy::too_many_arguments)]
fn cell(
    b: &mut Brush,
    rect: Rect,
    s: &Style,
    st: State,
    l: &CellLook<'_>,
    p: &PortaInk,
    m: &Map,
    kn: &Knob,
) {
    let Some(kl) = bd::look(l) else {
        return;
    };
    let k = m.k;
    let (cx, cy) = kn.c;
    // The inline names end where their wells do, FIELD_PAD inside the panel's moulding;
    // the column names keep to their cell, and to the panel's field: up to 2 points off
    // their knob's centre where the field ends nearer than the cell.
    let (f0, f1) = field_of(cx);
    let lx = cx + kn.r + 12.0;
    let avail = if kn.inline {
        f1 - lx
    } else {
        (kn.cell.2 + 4.0).min(2.0 * ((cx - f0).min(f1 - cx) + 2.0))
    };
    let name = fit_caps(b, s, m, 11.5, p.label, 0.10, Src::Key(kn.label), avail);
    if kn.inline {
        name.put(
            b,
            s,
            m,
            (lx, cy - 7.0),
            110.0,
            Align2::LEFT_CENTER,
            Src::Key(kn.label),
        );
    } else {
        let half = text_w(b, s, m, &name, Src::Key(kn.label)) * 0.5;
        let nx = cx.clamp(f0 + half, (f1 - half).max(f0 + half));
        name.put(
            b,
            s,
            m,
            // 2 points over the board's (r51, Modulus's second pass): the top tick of its
            // scale 0.3 em or more under the letters at every scale («ticked»).
            (nx, kn.cell.1 + 2.0 + 9.0),
            kn.cell.2 + 20.0,
            Align2::CENTER_CENTER,
            Src::Key(kn.label),
        );
    }
    soft(
        b, s, m, p, kn.c, kn.r, kl.value, kn.from, kn.ticks, kn.marks,
    );
    let c = m.p(cx, cy);
    if st.hovered || st.active {
        b.circle_stroke(c, (kn.r + 0.5) * k, k, with_alpha(p.acc, 0.55));
    }
    let wr = (kn.value)(rect, s);
    part::well(b, wr, 3.0 * k, p.well, p.well_edge, p.white, k);
    readout(
        b,
        s,
        m,
        p,
        wr,
        l.value,
        if kn.inline { Some(8.0) } else { None },
    );
    bd::marks(b, c, (kn.r + 11.0) * k, s, st, l);
}

/// The style's two lines: what the step does, and how it listens and moves.
fn style_lines(style: cantus_dsp::porta::Style) -> (String, String) {
    let spec = style.spec();
    let a = frame::tr(match spec.mode {
        Mode::Down => "face.porta.does.down",
        Mode::Up => "face.porta.does.up",
        Mode::Duck => "face.porta.does.duck",
    });
    let det = frame::tr(if spec.rms_ms > 0.0 {
        "face.porta.rms"
    } else {
        "face.porta.peak"
    });
    let how = frame::tr(if spec.follow {
        "face.porta.follows"
    } else if spec.shape < 0.05 {
        "face.porta.lines"
    } else {
        "face.porta.curve"
    });
    let mut b = String::new();
    fill(&mut b, "face.porta.listens", &[&det, &how]);
    (a.to_string(), b)
}

/// Style: the stepped rotary with its six words (each a key; the knob steps on a click, a
/// drag or the wheel), the two lines saying what it does, and what opens the door.
fn style_panel(
    host: &mut dyn FxHost,
    st: &mut super::State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &PortaInk,
    gs: &GateSettings,
) {
    let k = m.k;
    let face = &mut st.door;
    let y = DECK_Y;
    let (cy, r) = (y + 90.0, 24.0f32);
    // The board's rotary sits at x 115; a language's longer word («Ascendente») moves it
    // toward the other side until every word stands FIELD_PAD inside the moulding, as far
    // as that side's words allow (each measured chosen, its semi-bold, so it never moves
    // on a click).
    let cx = {
        let (f0, f1) = field_of(115.0);
        let (mut over, mut room) = (0.0f32, f32::INFINITY);
        let (mut over_l, mut room_r) = (0.0f32, f32::INFINITY);
        let semi = sans(11.5, p.label, Weight::SemiBold);
        with_brush(ui.painter(), |b| {
            for (i, key) in super::STYLE_KEYS.iter().enumerate() {
                let (_, cs) = cantus_dsp::math::sin_cos(part::ang(i as f32 / 5.0));
                let lx = 115.0 + (r + 15.0) * cs;
                let w = text_w(b, s, m, &semi, Src::Key(key));
                let (a, z) = if cs < -0.25 {
                    (lx - w, lx)
                } else if cs > 0.25 {
                    (lx, lx + w)
                } else {
                    (lx - w * 0.5, lx + w * 0.5)
                };
                over = over.max(z - f1);
                room = room.min(a - f0);
                over_l = over_l.max(f0 - a);
                room_r = room_r.min(f1 - z);
            }
        });
        115.0 - over.min(room.max(0.0)) + over_l.min(room_r.max(0.0))
    };
    let idx = gs.style.index();
    let name = host
        .spec()
        .param("style")
        .map_or("", |q| frame::tr(q.label_key));
    for (i, key) in super::STYLE_KEYS.iter().enumerate() {
        let a = part::ang(i as f32 / 5.0);
        let (sn, cs) = cantus_dsp::math::sin_cos(a);
        let (lx, ly) = (cx + (r + 15.0) * cs, cy + (r + 15.0) * sn);
        let dy = if sn > 0.5 {
            2.0
        } else if sn < -0.5 {
            -2.0
        } else {
            0.0
        };
        let on = i == idx;
        let words = |c: Color32| {
            if on {
                sans(11.5, c, Weight::SemiBold)
            } else {
                sans(11.5, c, Weight::Regular)
            }
        };
        let w = with_brush(ui.painter(), |b| {
            text_w(b, s, m, &words(p.label), Src::Key(key))
        });
        let (x0, align) = if cs < -0.25 {
            (lx - w, Align2::RIGHT_CENTER)
        } else if cs > 0.25 {
            (lx, Align2::LEFT_CENTER)
        } else {
            (lx - w * 0.5, Align2::CENTER_CENTER)
        };
        let base = ly + 4.0 + dy;
        let hit = m.r(x0 - 3.0, base - 12.0, w + 6.0, 16.0);
        face.hits.styles[i] = hit;
        let resp = ui.interact(hit, ui.id().with(("porta-style", i)), Sense::click());
        let word = frame::tr(key);
        resp.widget_info(|| {
            egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, on, word)
        });
        let sst = State::of(&resp, false).lit(on);
        with_brush(ui.painter(), |b| {
            let c = if on {
                p.acc_t
            } else if sst.hovered {
                p.ink
            } else {
                p.label
            };
            words(c).put(b, s, m, (lx, base), w + 8.0, align, Src::Key(key));
            if sst.focused {
                crate::kit::focus_ring(b, hit, 3.0 * k, s);
            }
        });
        let learnt = controls::stepped_offer(ui, s, host, "style", word, &resp);
        if resp.clicked() && !on && !learnt {
            host.set("style", i as f32, None);
        }
        if resp.hovered() {
            let long = super::style_words(cantus_dsp::porta::Style::from_index(i));
            hint::set_text(ui.ctx(), word, &long, Caps::NONE);
        }
    }
    // The rotary: its detents, the chosen one lit, and the knob.
    let knob = m.r(cx - r - 4.0, cy - r - 4.0, 2.0 * r + 8.0, 2.0 * r + 8.0);
    face.hits.style = knob;
    let resp = ui.interact(
        knob,
        ui.id().with("porta-style-knob"),
        Sense::click_and_drag(),
    );
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Slider, true, name));
    let kst = State::of(&resp, false);
    with_brush(ui.painter(), |b| {
        let c = m.p(cx, cy);
        for i in 0..6 {
            let a = part::ang(i as f32 / 5.0);
            let on = i == idx;
            b.segment(
                part::at(c, (r + 5.0) * k, a),
                part::at(c, (r + 10.0) * k, a),
                if on { 1.6 } else { 1.1 } * k,
                if on { p.acc } else { p.dim },
                false,
            );
        }
        soft(b, s, m, p, (cx, cy), r, idx as f32 / 5.0, None, 0, &[]);
        if kst.hovered || kst.active {
            b.circle_stroke(c, (r + 0.5) * k, k, with_alpha(p.acc, 0.55));
        }
        if kst.focused {
            crate::kit::focus_ring(b, knob, (r + 4.0) * k, s);
        }
    });
    let learnt = controls::stepped_offer(ui, s, host, "style", name, &resp);
    let drag_id = ui.id().with("porta-style-drag");
    if resp.drag_started() {
        ui.data_mut(|d| d.insert_temp(drag_id, (idx, 0.0f32)));
    }
    if resp.dragged() && !learnt {
        let (start, acc) = ui
            .data(|d| d.get_temp::<(usize, f32)>(drag_id))
            .unwrap_or((idx, 0.0));
        let acc = acc - resp.drag_delta().y / k;
        ui.data_mut(|d| d.insert_temp(drag_id, (start, acc)));
        let to = (start as f32 + (acc / 18.0).trunc()).clamp(0.0, 5.0) as usize;
        if to != idx {
            host.set("style", to as f32, Some("style"));
        }
    }
    if resp.drag_stopped() {
        host.end_gesture();
    }
    if resp.clicked() && !learnt {
        host.set("style", ((idx + 1) % 6) as f32, None);
    }
    if resp.hovered() {
        // The wheel steps once per notch's worth of scrolling.
        let wheel_id = ui.id().with("porta-style-wheel");
        let acc = ui.data(|d| d.get_temp::<f32>(wheel_id)).unwrap_or(0.0)
            + ui.input(|i| i.smooth_scroll_delta.y);
        let step = if acc >= 40.0 {
            Some((idx + 1).min(5))
        } else if acc <= -40.0 {
            Some(idx.saturating_sub(1))
        } else {
            None
        };
        ui.data_mut(|d| d.insert_temp(wheel_id, if step.is_some() { 0.0 } else { acc }));
        if let Some(to) = step.filter(|to| *to != idx) {
            host.set("style", to as f32, None);
        }
        hint::set_text(
            ui.ctx(),
            name,
            frame::tr("face.porta.style_tip"),
            Caps::NONE,
        );
    }
    // What the step does, in two lines.
    let lang = crate::i18n::locale();
    if face
        .words
        .as_ref()
        .is_none_or(|w| w.0 != idx || w.1 != lang)
    {
        let (a, b) = style_lines(gs.style);
        face.words = Some((idx, lang, a, b));
    }
    if let Some((_, _, a, b2)) = &face.words {
        with_brush(ui.painter(), |b| {
            sans(11.5, p.label, Weight::Regular).put(
                b,
                s,
                m,
                (117.0, y + 148.0),
                188.0,
                Align2::CENTER_CENTER,
                Src::Str(a),
            );
            sans(11.5, p.dim, Weight::Regular).put(
                b,
                s,
                m,
                (117.0, y + 164.0),
                188.0,
                Align2::CENTER_CENTER,
                Src::Str(b2),
            );
        });
    }
    // What opens the door: in Cantus, the key's level or a track's notes.
    if host.daw().is_some() {
        trig_bat(host, ui, s, m, p, gs, &mut face.hits);
    } else {
        face.hits.trig = [Rect::NOTHING; 2];
        face.hits.trig_nut = Rect::NOTHING;
    }
}

/// «Opens on»: a bat toggle between Level and Notes. Each word is a key choosing its place
/// (one undo step), the nut steps to the other; both learn `trig`.
#[allow(clippy::too_many_arguments)]
fn trig_bat(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &PortaInk,
    gs: &GateSettings,
    hits: &mut Hits,
) {
    let k = m.k;
    let (cx, cy) = (117.0f32, DECK_Y + 244.0);
    let now = gs.midi as usize;
    let name = host
        .spec()
        .param("trig")
        .map_or("", |q| frame::tr(q.label_key));
    with_brush(ui.painter(), |b| {
        caps(11.5, p.label, 0.10).put(
            b,
            s,
            m,
            (cx, cy - 44.0),
            180.0,
            Align2::CENTER_CENTER,
            Src::Key("fx.gate.trig"),
        );
    });
    let angles = [-55.0f32, 55.0];
    for (i, key) in ["gate.trig.0", "gate.trig.1"].iter().enumerate() {
        let a = (angles[i] - 90.0).to_radians();
        let (sn, cs) = cantus_dsp::math::sin_cos(a);
        let (lx, ly) = (
            cx + 36.0 * cs + if i == 0 { -2.0 } else { 2.0 },
            cy + 36.0 * sn,
        );
        let on = i == now;
        let words = if on {
            sans(11.5, p.acc_t, Weight::SemiBold)
        } else {
            sans(11.5, p.dim, Weight::Regular)
        };
        let w = with_brush(ui.painter(), |b| text_w(b, s, m, &words, Src::Key(key)));
        let x0 = if i == 0 { lx - w } else { lx };
        let hit = m.r(x0 - 3.0, ly + 4.0 - 12.0, w + 6.0, 16.0);
        hits.trig[i] = hit;
        let resp = ui.interact(hit, ui.id().with(("porta-trig", i)), Sense::click());
        let word = frame::tr(key);
        resp.widget_info(|| {
            egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, on, word)
        });
        let sst = State::of(&resp, false).lit(on);
        with_brush(ui.painter(), |b| {
            let words = if sst.hovered && !on {
                sans(11.5, p.label, Weight::Regular)
            } else {
                words
            };
            let align = if i == 0 {
                Align2::RIGHT_CENTER
            } else {
                Align2::LEFT_CENTER
            };
            words.put(b, s, m, (lx, ly + 4.0), w + 8.0, align, Src::Key(key));
            if sst.focused {
                crate::kit::focus_ring(b, hit, 3.0 * k, s);
            }
        });
        let learnt = controls::stepped_offer(ui, s, host, "trig", name, &resp);
        if resp.clicked() && !on && !learnt {
            host.set("trig", i as f32, None);
        }
        if resp.hovered() {
            hint::set_text(ui.ctx(), name, frame::tr("gate.trig_tip"), Caps::NONE);
        }
    }
    // The nut and its lever.
    let c = m.p(cx, cy);
    let nut = Rect::from_center_size(c, Vec2::splat(30.0 * k));
    hits.trig_nut = nut;
    let resp = ui.interact(nut, ui.id().with("porta-trig-nut"), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, name));
    let sst = State::of(&resp, false);
    with_brush(ui.painter(), |b| {
        let mut hex = [Pos2::ZERO; 7];
        for (i, q) in hex.iter_mut().enumerate().take(6) {
            *q = part::at(c, 13.0 * k, (30.0 + 60.0 * i as f32).to_radians());
        }
        hex[6] = hex[0];
        let (hi, lo) = (p.nut_hi, p.nut_lo);
        let top = c.y - 13.0 * k;
        for i in 0..6 {
            let (a, bq) = (hex[i], hex[i + 1]);
            let at = |q: Pos2| mix(hi, lo, ((q.y - top) / (26.0 * k)).clamp(0.0, 1.0));
            b.shaded_tri([c, a, bq], [at(c), at(a), at(bq)]);
        }
        b.polyline(&hex, 0.8 * k, p.black);
        let spot = c + vec2(-0.1 * 9.0 * k, -0.15 * 9.0 * k);
        shaded_disc(b, c, 9.0 * k, |q| {
            mix(
                p.bush_hi,
                p.bush_lo,
                (q.distance(spot) / (12.0 * k)).clamp(0.0, 1.0),
            )
        });
        let a = (angles[now] - 90.0).to_radians();
        let tip = part::at(c, 24.0 * k, a);
        b.segment(c, tip, 5.5 * k, p.lever, true);
        let ts = tip + vec2(-0.7 * k, -0.6 * k);
        shaded_disc(b, tip, 3.6 * k, |q| {
            mix(
                p.white,
                p.tip_lo,
                (q.distance(ts) / (5.0 * k)).clamp(0.0, 1.0),
            )
        });
        if sst.hovered {
            b.circle_stroke(c, 14.5 * k, k, with_alpha(p.acc, 0.55));
        }
        if sst.focused {
            crate::kit::focus_ring(b, nut, 15.0 * k, s);
        }
    });
    let learnt = controls::stepped_offer(ui, s, host, "trig", name, &resp);
    if resp.clicked() && !learnt {
        host.set("trig", (1 - now) as f32, None);
    }
    if resp.hovered() {
        hint::set_text(ui.ctx(), name, frame::tr("gate.trig_tip"), Caps::NONE);
    }
}

/// A menu box as the board draws it at board `(x, y, w, h)` with `text`; returns its
/// response. Its list opens under it while it is open (`open` kept by `id`).
#[allow(clippy::too_many_arguments)]
fn menu_box(
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &PortaInk,
    (x, y, w, h): (f32, f32, f32, f32),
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
    let sst = State::of(&resp, open);
    with_brush(ui.painter(), |b| {
        let lift = if sst.hovered || open { 0.12 } else { 0.06 };
        b.rrect(
            r,
            3.0 * k,
            Fill::V(mix(p.key, p.white, lift), mix(p.key, p.black, 0.15)),
        );
        b.rrect_stroke(r, 3.0 * k, k, p.key_edge);
        sans(12.0, p.label, Weight::Regular).put(
            b,
            s,
            m,
            (x + 10.0, y + h * 0.5 + 4.2),
            w - 34.0,
            Align2::LEFT_CENTER,
            Src::Str(text),
        );
        let (tx, ty) = (x + w - 14.0, y + h * 0.5);
        b.polygon(
            &[
                m.p(tx - 4.5, ty - 2.0),
                m.p(tx + 4.5, ty - 2.0),
                m.p(tx, ty + 3.5),
            ],
            p.label,
        );
        if sst.focused {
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

/// A row of keys at board `(x, y, w, h)`, the `chosen` lit: returns the rects and the one
/// clicked. `learn` is the stepped parameter they set (its menu and learn).
#[allow(clippy::too_many_arguments)]
fn segments(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &PortaInk,
    (x, y, w, h): (f32, f32, f32, f32),
    words: &[&str],
    tips: &[&str],
    chosen: usize,
    learn: &'static str,
    out: &mut [Rect],
) -> Option<usize> {
    let k = m.k;
    let frame_r = m.r(x, y, w, h);
    with_brush(ui.painter(), |b| {
        b.rrect(frame_r, 4.0 * k, Fill::Solid(mix(p.key, p.black, 0.25)));
        b.rrect_stroke(frame_r, 4.0 * k, k, p.key_edge);
    });
    let name = host
        .spec()
        .param(learn)
        .map_or("", |q| frame::tr(q.label_key));
    let cw = w / words.len() as f32;
    let mut picked = None;
    for (i, word) in words.iter().enumerate() {
        let r = m.r(x + i as f32 * cw, y, cw, h);
        if let Some(slot) = out.get_mut(i) {
            *slot = r;
        }
        let on = i == chosen;
        let resp = ui.interact(r, ui.id().with(("porta-seg", learn, i)), Sense::click());
        resp.widget_info(|| {
            egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, on, *word)
        });
        let sst = State::of(&resp, false).lit(on);
        with_brush(ui.painter(), |b| {
            let inner = m.r(x + i as f32 * cw + 2.0, y + 2.0, cw - 4.0, h - 4.0);
            if on {
                b.rrect(inner, 3.0 * k, Fill::V(mix(p.acc, p.white, 0.15), p.acc));
            } else if sst.hovered {
                b.rrect(inner, 3.0 * k, Fill::Solid(with_alpha(p.white, 0.06)));
            }
            let words = if on {
                sans(
                    11.5,
                    if p.light { p.white } else { p.seg_ink },
                    Weight::SemiBold,
                )
            } else {
                sans(11.5, p.label, Weight::Regular)
            };
            words.put(
                b,
                s,
                m,
                (x + i as f32 * cw + cw * 0.5, y + h * 0.5 + 4.2),
                cw - 2.0,
                Align2::CENTER_CENTER,
                Src::Str(word),
            );
            if sst.focused {
                crate::kit::focus_ring(b, r, 3.0 * k, s);
            }
        });
        let learnt = controls::stepped_offer(ui, s, host, learn, name, &resp);
        if resp.clicked() && !on && !learnt {
            picked = Some(i);
        }
        if resp.hovered() {
            hint::set_text(
                ui.ctx(),
                word,
                tips.get(i).copied().unwrap_or(""),
                Caps::NONE,
            );
        }
    }
    picked
}

/// The Key panel: where the key comes from, what you hear, the key's two filters (knobs)
/// and their slope.
fn key_panel(
    host: &mut dyn FxHost,
    st: &mut super::State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &PortaInk,
    gs: &GateSettings,
) {
    let y = DECK_Y;
    let (x, w) = (814.0f32, 158.0f32);
    let rev = host.revision();
    if st.key.as_ref().is_none_or(|(r, _)| *r != rev) {
        st.key = Some((rev, host.key_source()));
    }
    let id = ui.id().with("porta-key-source");
    let tip = frame::tr("gate.key_tip");
    let name = frame::tr("face.porta.source");
    match st.key.as_ref().and_then(|(_, k)| k.as_ref()) {
        Some(KeySource::Strips {
            current,
            label,
            options,
        }) => {
            let current = *current;
            let (r, _, at) = menu_box(ui, s, m, p, (x, y + 40.0, w, 26.0), id, label, name, tip);
            st.door.hits.source = r;
            if let Some(at) = at {
                let mut items = vec![frame::radio(Src::Key("gate.key_own"), current.is_none())];
                items.extend(
                    options
                        .iter()
                        .map(|(sid, text)| frame::radio(Src::Str(text), current == Some(*sid))),
                );
                if let Some(i) = controls::list(ui, s, id, at, w.max(180.0), &items) {
                    let target = if i == 0 {
                        None
                    } else {
                        options.get(i - 1).map(|o| o.0)
                    };
                    drop(items);
                    host.set_key_source(KeyTarget::Strip(target));
                }
            }
        }
        Some(KeySource::Switch(on)) => {
            let on = *on;
            let text = frame::tr(if on {
                "gate.key.sidechain"
            } else {
                "gate.key.own"
            });
            let (r, _, at) = menu_box(ui, s, m, p, (x, y + 40.0, w, 26.0), id, text, name, tip);
            st.door.hits.source = r;
            if let Some(at) = at {
                let items = [
                    frame::radio(Src::Key("gate.key.own"), !on),
                    frame::radio(Src::Key("gate.key.sidechain"), on),
                ];
                if let Some(i) = controls::list(ui, s, id, at, w, &items) {
                    host.set_key_source(KeyTarget::Switch(i == 1));
                }
            }
        }
        None => st.door.hits.source = Rect::NOTHING,
    }
    with_brush(ui.painter(), |b| {
        caps(11.5, p.label, 0.10).put(
            b,
            s,
            m,
            (893.0, y + 86.0),
            w,
            Align2::CENTER_CENTER,
            Src::Key("fx.gate.listen"),
        );
        caps(11.5, p.label, 0.10).put(
            b,
            s,
            m,
            (x, y + 257.0),
            80.0,
            Align2::LEFT_CENTER,
            Src::Key("fx.gate.key_slope"),
        );
    });
    let up = gs.style.spec().mode == Mode::Up;
    let hear = [
        frame::tr("gate.hear.0"),
        frame::tr("gate.hear.1"),
        frame::tr(if up { "gate.hear.2up" } else { "gate.hear.2" }),
    ];
    let tips = [
        frame::tr("gate.hear.0_tip"),
        frame::tr("gate.hear.1_tip"),
        frame::tr(if up {
            "gate.hear.2up_tip"
        } else {
            "gate.hear.2_tip"
        }),
    ];
    let now = (host.spec().get("listen").round().max(0.0) as usize).min(2);
    if let Some(i) = segments(
        host,
        ui,
        s,
        m,
        p,
        (x, y + 94.0, w, 26.0),
        &hear,
        &tips,
        now,
        "listen",
        &mut st.door.hits.hear,
    ) {
        host.set("listen", i as f32, None);
    }
    let slope = [12.0f32, 24.0, 48.0]
        .iter()
        .position(|v| (gs.key_slope - v).abs() < 0.5)
        .unwrap_or(1);
    let tip = frame::tr("gate.slope_tip");
    if let Some(i) = segments(
        host,
        ui,
        s,
        m,
        p,
        (896.0, y + 240.0, 76.0, 24.0),
        &["12", "24", "48"],
        &[tip, tip, tip],
        slope,
        "key_slope",
        &mut st.door.hits.slope,
    ) {
        host.set("key_slope", [12.0, 24.0, 48.0][i], None);
    }
}

/// Played by notes, the Key panel becomes the Notes': the track whose notes open the door,
/// Velocity (a knob), and what a note does.
fn notes_panel(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &PortaInk,
    face: &mut Face,
) {
    let y = DECK_Y;
    let (x, w) = (814.0f32, 158.0f32);
    face.hits.hear = [Rect::NOTHING; 3];
    face.hits.slope = [Rect::NOTHING; 3];
    with_brush(ui.painter(), |b| {
        caps(11.5, p.label, 0.10).put(
            b,
            s,
            m,
            (x, y + 50.0),
            w,
            Align2::LEFT_CENTER,
            Src::Key("face.porta.from"),
        );
        let note = sans(11.5, p.dim, Weight::Regular);
        for (i, key) in [
            "face.porta.note_a",
            "face.porta.note_b",
            "face.porta.note_c",
        ]
        .iter()
        .enumerate()
        {
            note.put(
                b,
                s,
                m,
                (893.0, y + 214.0 + i as f32 * 16.0),
                w + 10.0,
                Align2::CENTER_CENTER,
                Src::Key(key),
            );
        }
    });
    let Some((app, strip, effect)) = host.daw() else {
        face.hits.source = Rect::NOTHING;
        return;
    };
    let current = app
        .project()
        .effect(strip, effect)
        .and_then(|e| e.midi_from);
    let name = current
        .and_then(|id| app.project().track(id))
        .map(|t| t.name.clone())
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| frame::tr("gate.midi_none").to_string());
    let id = ui.id().with(("porta-notes-from", effect.0));
    let (r, _, at) = menu_box(
        ui,
        s,
        m,
        p,
        (x, y + 58.0, w, 26.0),
        id,
        &name,
        frame::tr("face.porta.from_name"),
        frame::tr("gate.midi_tip"),
    );
    face.hits.source = r;
    if let Some(at) = at {
        let tracks: Vec<(TrackId, String)> = app
            .project()
            .tracks
            .iter()
            .map(|t| (t.id, t.name.clone()))
            .collect();
        let mut items = vec![frame::radio(Src::Key("gate.midi_none"), current.is_none())];
        items.extend(
            tracks
                .iter()
                .map(|(tid, n)| frame::radio(Src::Str(n), current == Some(*tid))),
        );
        if let Some(i) = controls::list(ui, s, id, at, w.max(180.0), &items) {
            let source = if i == 0 { None } else { Some(tracks[i - 1].0) };
            if source != current {
                app.exec(Command::SetEffectMidiSource {
                    strip,
                    effect,
                    source,
                });
            }
        }
    }
}

/// The pad the hits are written to, chosen in a list (the right-click of «To MIDI clip»).
pub(super) fn pad_items(st: &mut super::State) -> (u8, Vec<(u8, String)>) {
    let pads = st
        .pads
        .get_or_insert_with(|| {
            cantus_core::PulsusParams::default()
                .pads
                .iter()
                .map(|p| (p.pitch, crate::app::localized_pad_name(p)))
                .collect()
        })
        .clone();
    (super::hit_pitch(st), pads)
}

/// The rows of the pad list.
pub(super) fn pad_rows(pads: &[(u8, String)], pitch: u8) -> Vec<Item<'_>> {
    pads.iter()
        .map(|(n, w)| frame::radio(Src::Str(w), *n == pitch))
        .collect()
}

/// Where the key comes from, in words (the key filter's gutter).
pub(super) fn source_words(host: &mut dyn FxHost, st: &mut super::State) -> String {
    let rev = host.revision();
    if st.key.as_ref().is_none_or(|(r, _)| *r != rev) {
        st.key = Some((rev, host.key_source()));
    }
    match st.key.as_ref().and_then(|(_, k)| k.as_ref()) {
        Some(KeySource::Strips { label, .. }) => label.clone(),
        Some(KeySource::Switch(true)) => frame::tr("gate.key.sidechain").to_string(),
        _ => frame::tr("gate.key_own").to_string(),
    }
}
