//! Flexus as **the fan** (round 51, ADR 0190's way; the approved board
//! `docs/round51/faces3/flexus-A.png`, «Abanico», and `flexus-A-env.png`): the tube between
//! two knobs. One CRT draws what a flanger is (`flexus_tube.rs`: the wet's delay against the
//! dry across, frequency up, the comb's notches a fan rushing up at zero); Depth and Feedback
//! flank it as the heroes — each draws on the tube, the reach and the peaks. Under it one
//! violet-lacquer deck: the Sweep section led by its three-way bat toggle, showing only the
//! controls of the way chosen (LFO: Rate, Clock, Shape, Stereo phase; Envelope: Attack,
//! Release, Sensitivity; Manual: Position), the Path (through zero, invert, the plain delay)
//! and the Output (Mix, Output).
//!
//! Its skin is the unit's (ADR 0074's sheet): the 70s stomp box's violet lacquer with a fine
//! flake, skirted knobs with a lit rim, bat toggles on hex nuts, a riveted nickel badge,
//! screws, condensed letters as written. The covering and the knobs are the unit's in every
//! theme (`skin::boards`'s three rooms); the tube stays dark, and in Night its phosphor
//! blooms (the kit's glow rings, no blur).
//!
//! The needle is the unit's telemetry (`T_DELAY_MS`): it moves only with the unit's blocks
//! and holds when they stop, and then the face asks for no frame (ADR 0192).

use super::super::board::{self as bd, Map, Words};
use super::super::host::FxHost;
use super::super::{controls, frame, modfx};
use super::tube::{self, Law};
use crate::kit::board as part;
use crate::kit::brush::Baked;
use crate::kit::cell::CellLook;
use crate::kit::color::{mix, with_alpha};
use crate::kit::hint::{self, Caps};
use crate::kit::skin::boards::{FlexusInk, FlexusPal, FLEXUS_ROOMS};
use crate::kit::skin::textures::{self, Tile};
use crate::kit::skin::Weight;
use crate::kit::text::Src;
use crate::kit::{with_brush, Brush, Fill, State, Style};
use cantus_dsp::flexus::{FlexusSettings, Mode, T_DELAY_MS};
use cantus_dsp::modfx_clock::tel;
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect, Sense, Vec2};
use std::f32::consts::PI;
use std::fmt::Write as _;

/// The deck on the board (x, y, w, h).
const DECK: (f32, f32, f32, f32) = (14.0, 372.0, 972.0, 234.0);
const PY: f32 = 372.0;
/// The heroes' centres.
const DEPTH_C: (f32, f32) = (96.0, 188.0);
const FB_C: (f32, f32) = (904.0, 188.0);
/// How far back the ghosts sit behind the needle in the LFO: a 56th of a cycle each (on the
/// board's triangle at 8 ms, 0.28 ms).
const GHOST_STEP: f64 = 1.0 / 56.0;
/// How long the needle may wait for the next block before the face rests.
const STALE_S: f64 = 0.25;
/// How often the envelope's trail keeps a place.
const TRAIL_S: f64 = 0.06;

/// Where each control was drawn last frame (tests point at them).
#[derive(Copy, Clone, Debug)]
pub struct Hits {
    pub depth: Rect,
    pub fb: Rect,
    /// LFO, Envelope, Manual: the bat's words; and its nut (a click steps on).
    pub mode: [Rect; 3],
    pub mode_nut: Rect,
    /// The rate (or note value), the clock (Free, Sync), the shapes (sine, triangle), the
    /// stereo phase: the LFO's.
    pub rate: Rect,
    pub clock: [Rect; 2],
    pub shapes: [Rect; 2],
    pub spread: Rect,
    /// The envelope's.
    pub att: Rect,
    pub rel: Rect,
    pub sens: Rect,
    /// The hand's.
    pub manual: Rect,
    /// Off, On.
    pub tz: [Rect; 2],
    pub invert: [Rect; 2],
    pub delay: Rect,
    pub mix: Rect,
    pub out: Rect,
    /// The tube's glass.
    pub tube: Rect,
}

impl Default for Hits {
    fn default() -> Self {
        let n = Rect::NOTHING;
        Hits {
            depth: n,
            fb: n,
            mode: [n; 3],
            mode_nut: n,
            rate: n,
            clock: [n; 2],
            shapes: [n; 2],
            spread: n,
            att: n,
            rel: n,
            sens: n,
            manual: n,
            tz: [n; 2],
            invert: [n; 2],
            delay: n,
            mix: n,
            out: n,
            tube: n,
        }
    }
}

/// What the tube shows now (tests read it).
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct Now {
    /// The wet's delay against the dry now, ms: the telemetry's once the unit has run.
    pub tau: f32,
    /// Whether it is the telemetry's (else the sweep's start, from the settings).
    pub heard: bool,
    /// The notches named in the gutter, Hz, low to high, and how many.
    pub notches: [f32; tube::NAMED],
    pub count: usize,
    /// Where the needle just was, ms, and how many such ghosts.
    pub ghosts: [f32; 3],
    pub ghost_count: usize,
}

/// What the face remembers between frames.
#[derive(Debug, Default)]
pub struct Face {
    pub hits: Hits,
    pub now: Now,
    /// The tube's picture as drawn, and what it was drawn for.
    baked: Baked,
    baked_for: Option<(FlexusSettings, Rect, FlexusInk)>,
    buf: String,
    /// The telemetry last frame, and when it last moved: the needle moves while the unit
    /// runs; when it holds the face rests (a stopped song's units still run blocks).
    heard: (f32, f32),
    moved_at: Option<f64>,
    /// The LFO's phase and the needle's delay the last time the unit sounded: silent (the
    /// song stopped, nothing coming in) its blocks still turn the LFO, but the tube holds
    /// what was last heard (ADR 0192).
    held: Option<(f32, f32)>,
    /// What the held needle was heard with: a change of the sweep's ground lets it go.
    held_for: Option<(Mode, bool, f32, f32)>,
    /// The envelope's trail: where the needle was, newest first, and when it was kept.
    trail: [f32; 3],
    trail_n: usize,
    trail_at: f64,
    last_tau: f32,
}

/// Whether the unit's last block carried sound, in or out (silence is −200 dBFS; a tail
/// dies far under −150).
fn sounding(t: &[f32; 64]) -> bool {
    t[tel::BLOCKS] > 0.0 && (t[tel::IN_PEAK] > -150.0 || t[tel::OUT_PEAK] > -150.0)
}

impl Face {
    /// The needle moves: frames wanted.
    pub fn live(&self) -> bool {
        self.moved_at.is_some()
    }

    /// Note this frame's telemetry at `now` (seconds).
    fn heard(&mut self, t: &[f32; 64], now: f64) {
        let at = (t[tel::PHASE_L], t[T_DELAY_MS]);
        if sounding(t) && at != self.heard {
            self.heard = at;
            self.moved_at = Some(now);
        } else if self.moved_at.is_some_and(|w| now - w > STALE_S || now < w) {
            self.moved_at = None;
        }
    }

    /// The envelope's trail at `now`: a place kept every [`TRAIL_S`] while the needle moves,
    /// none when it rests.
    fn trail(&mut self, tau: f32, now: f64) {
        if !self.live() {
            self.trail_n = 0;
            self.last_tau = tau;
            self.trail_at = now;
            return;
        }
        if now - self.trail_at >= TRAIL_S || now < self.trail_at {
            self.trail.rotate_right(1);
            self.trail[0] = self.last_tau;
            self.trail_n = (self.trail_n + 1).min(3);
            self.last_tau = tau;
            self.trail_at = now;
        }
    }
}

/// Condensed words, as the board sets them.
fn cond(size: f32, color: Color32, weight: Weight) -> Words {
    let mut w = Words::new(size, color);
    w.face = Some((weight, true));
    w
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
    fs: &FlexusSettings,
) {
    let m = Map::window(body);
    let time = ui.input(|i| i.time);
    let face = &mut st.fan;
    face.heard(t, time);
    // The unit's accent, never the theme's modulation hue (round 32), at the board's scale.
    let s = modfx::body(s).scaled(m.k);
    let p = FlexusPal::pick(&FLEXUS_ROOMS, &crate::kit::tokens::current());
    // The needle: the telemetry's delay while the unit sounds, what it last heard while it
    // is silent, the sweep's start before it has sounded.
    let ground = (fs.mode, fs.through_zero, fs.depth_ms, fs.delay_ms);
    if sounding(t) {
        face.held = Some((t[tel::PHASE_L], t[T_DELAY_MS]));
        face.held_for = Some(ground);
    } else if face.held_for != Some(ground) || fs.mode == Mode::Manual {
        // Silent, and the sweep's ground moved (or the hand sets it): the place the
        // settings give, not one heard on another ground.
        face.held = None;
    }
    let seen = face.held.is_some();
    let (phase, tau) = face.held.unwrap_or((0.0, super::delay_at(fs, 0.0, 0.0).0));
    let mut ghosts = [0.0f32; 3];
    let mut gn = 0;
    match fs.mode {
        Mode::Lfo => {
            // Where the LFO carried it from: the same path a 56th of a cycle back, each.
            let c = f64::from(phase);
            let base = super::delay_at(fs, c, 0.0).0;
            for j in 1..=3 {
                let back = super::delay_at(fs, c + 1.0 - GHOST_STEP * j as f64, 0.0).0;
                let g = tau + back - base;
                if (g - tau).abs() > 0.02 {
                    ghosts[gn] = g;
                    gn += 1;
                }
            }
        }
        Mode::Envelope => {
            face.trail(tau, time);
            for g in &face.trail[..face.trail_n] {
                if (g - tau).abs() > 0.02 && gn < 3 {
                    ghosts[gn] = *g;
                    gn += 1;
                }
            }
        }
        Mode::Manual => {}
    }
    let law = Law::of(fs);
    let (named, count) = tube::notches_now(&law, tau);
    face.now = Now {
        tau,
        heard: seen,
        notches: named,
        count,
        ghosts,
        ghost_count: gn,
    };
    let (tx, ty, tw, th) = tube::TUBE;
    face.hits.tube = m.r(tx + 10.0, ty + 10.0, tw - 20.0, th - 20.0);
    st.display = Some(face.hits.tube);
    with_brush(&ui.painter_at(body), |b| {
        covering(b, &m, &p);
        tube::bezel(b, &m, &p);
    });
    let plot = Rect::from_min_max(m.p(tube::PX0, tube::PY0), m.p(tube::PX1, tube::PY1));
    // The plot's clip a touch wider: the dry's line on its left edge (plain) shows whole.
    with_brush(&ui.painter_at(plot.expand(2.0 * m.k)), |b| {
        let key = (*fs, plot, p);
        if face.baked_for != Some(key) || !b.replay(&face.baked) {
            face.baked = b.record(|b| tube::picture(b, &m, &p, fs));
            face.baked_for = Some(key);
        }
        tube::needle(b, &m, &p, fs, tau, &ghosts[..gn]);
    });
    let buf = &mut face.buf;
    with_brush(&ui.painter_at(body), |b| {
        tube::scales(b, &s, &m, &p, fs, tau, &named[..count], buf);
        tube::legend(b, &s, &m, &p, fs, tau, buf);
        if fs.mix == 0.0 {
            cond(12.0, p.ph_ink, Weight::SemiBold).put(
                b,
                &s,
                &m,
                (
                    (tube::PX0 + tube::PX1) * 0.5,
                    (tube::PY0 + tube::PY1) * 0.5 - 30.0,
                ),
                tube::PX1 - tube::PX0 - 40.0,
                Align2::CENTER_CENTER,
                Src::Key("face.flexus.idle"),
            );
        }
        reach_words(b, &s, &m, &p, fs, buf);
        badge(b, &s, &m, &p);
        deck(b, &s, &m, &p, fs);
    });
    if ui.rect_contains_pointer(face.hits.tube) {
        hint::set_text(
            ui.ctx(),
            frame::tr("face.flexus.title"),
            frame::tr("face.flexus.tube_tip"),
            Caps::NONE,
        );
    }
    let hits = &mut face.hits;
    knobs(host, ui, &s, &m, &p, fs, hits);
    switches(host, ui, &s, &m, &p, fs, hits);
}

/// The violet lacquer: a deep gloss with a fine silver flake and one soft highlight.
fn covering(b: &mut Brush, m: &Map, p: &FlexusInk) {
    let body = m.r(0.0, 38.0, 1000.0, 578.0);
    b.rect(b.snap_rect(body), Fill::V(p.lacq0, p.lacq1));
    // The board's flake (`grain`: 700 flecks in 120 × 120, r ≤ 0.7, opacity 0.15–0.22 —
    // Paper 0.5 — the layer at 0.35, Night's at 0.14): the kit's speck, twice as dense,
    // its relief measured against the board's.
    let flake = if p.light {
        0.12
    } else {
        0.065 - 0.039 * tube::bloom(p)
    };
    textures::lay(b, body, Tile::Speck, p.white, flake);
    let top = if p.light { 0.25 } else { 0.05 };
    b.rect(
        m.r(0.0, 38.0, 1000.0, 578.0 * 0.35),
        Fill::V(with_alpha(p.white, top), with_alpha(p.white, 0.0)),
    );
}

/// The reach under Depth: how far the sweep goes, round the dry or behind it.
fn reach_words(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &FlexusInk,
    fs: &FlexusSettings,
    buf: &mut String,
) {
    let (r0, r1) = tube::reach(fs);
    let second = if fs.through_zero {
        tube::fill(buf, "face.flexus.reach", &[&format_args!("{r1:.1}")]);
        "face.flexus.round_dry"
    } else {
        tube::fill(
            buf,
            "face.flexus.reach_plain",
            &[&format_args!("{r0:.1}"), &format_args!("{r1:.1}")],
        );
        "face.flexus.behind_dry"
    };
    let w = cond(11.5, p.dim, Weight::Medium);
    let cx = DEPTH_C.0;
    w.put(
        b,
        s,
        m,
        (cx, 310.0),
        170.0,
        Align2::CENTER_CENTER,
        Src::Str(buf),
    );
    w.put(
        b,
        s,
        m,
        (cx, 326.0),
        170.0,
        Align2::CENTER_CENTER,
        Src::Key(second),
    );
}

/// The badge: a small nickel plate riveted to the lacquer, the name in violet enamel — a
/// maker's mark, nothing to press.
fn badge(b: &mut Brush, s: &Style, m: &Map, p: &FlexusInk) {
    let k = m.k;
    let (cx, cy, w, h) = (FB_C.0, 320.0, 128.0, 38.0);
    let r = m.r(cx - w * 0.5, cy - h * 0.5, w, h);
    b.rrect(
        r.translate(vec2(0.0, 1.2 * k)),
        4.0 * k,
        Fill::Solid(with_alpha(p.black, 0.35)),
    );
    let n = tube::bloom(p);
    let nickel = [
        mix(p.nickel0, p.nickel_n0, n),
        mix(p.nickel1, p.nickel_n1, n),
        mix(p.nickel2, p.nickel_n2, n),
    ];
    b.rrect(
        r,
        4.0 * k,
        Fill::Stops(&[(0.0, nickel[0]), (0.5, nickel[1]), (1.0, nickel[2])]),
    );
    b.rrect_stroke(r.shrink(2.5 * k), 3.0 * k, k, with_alpha(p.badge_rule, 0.6));
    for rx in [cx - w * 0.5 + 8.0, cx + w * 0.5 - 8.0] {
        b.circle(m.p(rx, cy), 2.4 * k, Fill::V(p.white, p.nut_lo));
    }
    let name = mix(p.badge_name, p.badge_name_n, n);
    cond(14.0, name, Weight::SemiBold).caps(14.0 * 0.22).put(
        b,
        s,
        m,
        (cx, cy - 1.0),
        w - 24.0,
        Align2::CENTER_CENTER,
        Src::Str("FLEXUS"),
    );
    // The line sits low on the nickel, where it is darkest: its ink a touch deeper than the
    // board's so it keeps 4.5:1 there (the checker measured 4.44 at 200 %).
    cond(11.0, mix(p.badge_line, p.black, 0.4), Weight::Medium).put(
        b,
        s,
        m,
        (cx, cy + 12.0),
        w - 10.0,
        Align2::CENTER_CENTER,
        Src::Key("face.flexus.badge"),
    );
}

/// A section's name, written as it is: a violet bar before it, a printed rule after it to
/// the section's edge.
#[allow(clippy::too_many_arguments)]
fn title(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &FlexusInk,
    x: f32,
    y: f32,
    w: f32,
    key: &'static str,
) {
    let k = m.k;
    b.rrect(m.r(x, y - 10.0, 3.0, 12.0), 1.2 * k, Fill::Solid(p.acc));
    let words = cond(12.5, p.label, Weight::SemiBold);
    words.put(b, s, m, (x + 9.0, y), w, Align2::LEFT_CENTER, Src::Key(key));
    let x0 = x + 9.0 + tube::text_w(b, s, m, &words, Src::Key(key)) + 10.0;
    if x0 < x + w {
        let yy = b.snap_mid(m.p(0.0, y - 4.0).y);
        b.hline(m.p(x0, 0.0).x, m.p(x + w, 0.0).x, yy, k, p.rule);
    }
}

/// A control's name, centred over it.
#[allow(clippy::too_many_arguments)]
fn label(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    color: Color32,
    cx: f32,
    y: f32,
    size: f32,
    src: Src<'_>,
) {
    cond(size, color, Weight::SemiBold).put(b, s, m, (cx, y), 150.0, Align2::CENTER_CENTER, src);
}

/// The deck: the plate, its screws, the sections' names and the rules between them, and
/// the words that do not move.
fn deck(b: &mut Brush, s: &Style, m: &Map, p: &FlexusInk, fs: &FlexusSettings) {
    let k = m.k;
    let (x, y, w, h) = DECK;
    let r = m.r(x, y, w, h);
    b.rrect(
        r.translate(vec2(0.0, 2.0 * k)),
        7.0 * k,
        Fill::Solid(with_alpha(p.black, p.shade)),
    );
    b.rrect(
        r,
        7.0 * k,
        Fill::V(mix(p.plate, p.white, 0.05), mix(p.plate, p.black, 0.06)),
    );
    b.rrect_stroke(r, 7.0 * k, k, p.edge);
    b.hline(
        m.p(x + 7.0, 0.0).x,
        m.p(x + w - 7.0, 0.0).x,
        m.p(0.0, y + 1.0).y,
        0.8 * k,
        with_alpha(p.white, 0.10),
    );
    for (sx, sy) in [
        (x + 11.0, y + 11.0),
        (x + w - 11.0, y + 11.0),
        (x + 11.0, y + h - 11.0),
        (x + w - 11.0, y + h - 11.0),
    ] {
        part::screw(b, m.p(sx, sy), 4.0 * k, p.screw, p.white, p.black);
    }
    title(b, s, m, p, 34.0, PY + 30.0, 470.0, "face.flexus.sweep");
    title(b, s, m, p, 540.0, PY + 30.0, 220.0, "face.flexus.path");
    title(b, s, m, p, 786.0, PY + 30.0, 186.0, "face.flexus.output");
    for (lx, top) in [(176.0, PY + 52.0), (522.0, PY + 40.0), (768.0, PY + 40.0)] {
        let xx = b.snap_mid(m.p(lx, 0.0).x);
        b.vline(xx, m.p(0.0, top).y, m.p(0.0, PY + h - 18.0).y, k, p.rule);
    }
    label(
        b,
        s,
        m,
        p.label,
        92.0,
        PY + 62.0,
        12.0,
        Src::Key("fx.flexus.mode"),
    );
    if fs.mode == Mode::Lfo {
        label(
            b,
            s,
            m,
            p.label,
            360.0,
            PY + 62.0,
            12.0,
            Src::Key("face.flexus.clock"),
        );
        label(
            b,
            s,
            m,
            p.label,
            360.0,
            PY + 140.0,
            12.0,
            Src::Key("modfx.p.shape"),
        );
    }
    if fs.mode == Mode::Envelope {
        // The one caption that says what the lever cannot: the envelope follows the playing.
        let note = cond(11.5, p.dim, Weight::Medium);
        note.put(
            b,
            s,
            m,
            (92.0, PY + 186.0),
            150.0,
            Align2::CENTER_CENTER,
            Src::Key("face.flexus.env_a"),
        );
        note.put(
            b,
            s,
            m,
            (92.0, PY + 202.0),
            150.0,
            Align2::CENTER_CENTER,
            Src::Key("face.flexus.env_b"),
        );
    }
    label(
        b,
        s,
        m,
        p.label,
        600.0,
        PY + 70.0,
        12.0,
        Src::Key("fx.flexus.tz"),
    );
    label(
        b,
        s,
        m,
        p.label,
        600.0,
        PY + 148.0,
        12.0,
        Src::Key("fx.flexus.invert"),
    );
}

/// A disc of `n` slices round `c`, radius `r`, each vertex coloured by `at` (a radial or a
/// linear gradient laid as geometry: the GPU and the CPU renderer blend it alike).
fn shaded_disc(b: &mut Brush, c: Pos2, rim: &[Pos2], at: impl Fn(Pos2) -> Color32) {
    let cc = at(c);
    for i in 0..rim.len() {
        let (p0, p1) = (rim[i], rim[(i + 1) % rim.len()]);
        b.shaded_tri([c, p0, p1], [cc, at(p0), at(p1)]);
    }
}

/// A skirted knob (`KnobShape::Skirted`) as the board draws it, at board centre `(cx, cy)`
/// and radius `r`: its printed scale (`marks`: a tick's index and its word), the value's arc
/// from `from` (none: no arc), the wide black skirt with its silver index line, the fluted
/// cap (the heroes' with a violet inlay at the index), and the lit rim that shows its whole
/// size on any plate. `dim`: it does nothing now — it recedes toward the plate, its rim kept.
#[allow(clippy::too_many_arguments)]
fn skirted(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &FlexusInk,
    (cx, cy): (f32, f32),
    r: f32,
    v: f32,
    from: Option<f32>,
    ticks: usize,
    marks: &[(usize, &str)],
    dim: bool,
) {
    let k = m.k;
    let c = m.p(cx, cy);
    let rs = r * k;
    let fade = |col: Color32| if dim { mix(col, p.plate, 0.45) } else { col };
    let scale = if dim {
        with_alpha(p.scale, 0.5)
    } else {
        p.scale
    };
    let n = ticks.max(2);
    for i in 0..n {
        let a = part::ang(i as f32 / (n - 1) as f32);
        let word = marks
            .iter()
            .find(|(j, _)| *j == i)
            .map(|(_, w)| *w)
            .filter(|w| !w.is_empty());
        let (len, w) = if word.is_some() {
            (10.0, 1.3)
        } else {
            (8.0, 1.0)
        };
        b.segment(
            part::at(c, (r + 5.0) * k, a),
            part::at(c, (r + len) * k, a),
            w * k,
            scale,
            false,
        );
        if let Some(word) = word {
            let words = cond(11.5, scale, Weight::Medium);
            let hw = tube::text_w(b, s, m, &words, Src::Str(word)) * 0.5;
            let (sn, cs) = cantus_dsp::math::sin_cos(a);
            let rr = r + 14.0 + cs.abs() * hw + sn.abs() * 11.5 * 0.45;
            let (lx, ly) = (cx + rr * cs, cy + rr * sn);
            words.put(
                b,
                s,
                m,
                (lx, ly + 11.5 * 0.36),
                hw * 2.0 + 8.0,
                Align2::CENTER_CENTER,
                Src::Str(word),
            );
        }
    }
    if let Some(from) = from.filter(|f| !dim && (v - f).abs() > 1e-3) {
        b.arc(
            c,
            (r + 2.6) * k,
            part::ang(v.min(from)),
            part::ang(v.max(from)),
            2.8 * k,
            p.acc,
            true,
        );
    }
    part::round_shadow(b, c, rs, 2.0 * k, p.black, if dim { 0.3 } else { 0.55 });
    b.circle(
        c,
        rs,
        Fill::V(
            fade(mix(p.skirt, p.white, 0.16)),
            fade(mix(p.skirt, p.black, 0.4)),
        ),
    );
    let a = part::ang(v);
    b.segment(
        part::at(c, rs * 0.70, a),
        part::at(c, rs - 2.2 * k, a),
        (rs * 0.07).max(1.8 * k),
        fade(p.index),
        false,
    );
    // The fluted cap: twenty flutes, lit from above.
    let cr = rs * 0.66;
    let mut rim = [Pos2::ZERO; 40];
    for (i, q) in rim.iter_mut().enumerate() {
        let aa = 2.0 * PI * i as f32 / 40.0;
        *q = part::at(c, if i % 2 == 0 { cr } else { cr * 0.93 }, aa);
    }
    let (top, bottom) = (
        fade(mix(p.skirt, p.white, 0.26)),
        fade(mix(p.skirt, p.black, 0.2)),
    );
    shaded_disc(b, c, &rim, |q| {
        mix(
            top,
            bottom,
            ((q.y - (c.y - cr)) / (2.0 * cr)).clamp(0.0, 1.0),
        )
    });
    // Its top: a soft light up and left.
    let tr = cr * 0.8;
    let mut rim = [Pos2::ZERO; 32];
    for (i, q) in rim.iter_mut().enumerate() {
        *q = part::at(c, tr, 2.0 * PI * i as f32 / 32.0);
    }
    let spot = c + vec2(-0.2 * tr, -0.4 * tr);
    let (hi, lo) = (fade(mix(p.skirt, p.white, 0.22)), fade(p.skirt));
    shaded_disc(b, c, &rim, |q| {
        mix(hi, lo, (q.distance(spot) / (1.6 * tr)).clamp(0.0, 1.0))
    });
    if r >= 34.0 {
        let inlay = if p.light { p.inlay_paper } else { p.acc };
        b.circle(part::at(c, cr * 0.62, a), 2.4 * k, Fill::Solid(fade(inlay)));
    }
    let rim_ink = if dim {
        mix(p.rim, p.plate, 0.35)
    } else {
        p.rim
    };
    b.circle_stroke(c, rs - 0.7 * k, 1.4 * k, rim_ink);
}

/// A readout in its well (screen `well`): the number, then its unit set apart in a dim ink,
/// the pair centred.
#[allow(clippy::too_many_arguments)]
fn readout(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &FlexusInk,
    well: Rect,
    text: &str,
    size: f32,
    dim: bool,
) {
    let (num, unit) = bd::split(text);
    let value = cond(size, if dim { p.dim } else { p.ink }, Weight::SemiBold);
    let units = cond(11.5, p.dim, Weight::Medium);
    let vw = tube::text_w(b, s, m, &value, Src::Str(num)) * m.k;
    let uw = if unit.is_empty() {
        0.0
    } else {
        tube::text_w(b, s, m, &units, Src::Str(unit)) * m.k + 3.0 * m.k
    };
    let x0 = well.center().x - (vw + uw) * 0.5;
    let band = |x: f32, w: f32| {
        Rect::from_min_max(pos2(x, well.top()), pos2(x + w + 2.0 * m.k, well.bottom()))
    };
    value.put_in(b, s, m.tk, band(x0, vw), egui::Align::Min, Src::Str(num));
    if !unit.is_empty() {
        units.put_in(
            b,
            s,
            m.tk,
            band(x0 + vw + 3.0 * m.k, uw),
            egui::Align::Min,
            Src::Str(unit),
        );
    }
}

/// A knob on the face: its parameter, its name, its place and size, its printed scale, its
/// well.
struct Knob {
    key: &'static str,
    label: &'static str,
    c: (f32, f32),
    r: f32,
    label_y: f32,
    label_size: f32,
    ticks: usize,
    marks: &'static [(usize, &'static str)],
    /// Where the value's arc starts (0 … 1): the travel's start for an amount, the middle
    /// for a signed one.
    from: Option<f32>,
    /// The well: its top, width and height.
    well: (f32, f32, f32),
    value_size: f32,
    /// Its cell's width on the board, and its well's (the typed value's field).
    width: f32,
    value: fn(Rect, &Style) -> Rect,
    on: bool,
    why: &'static str,
}

/// A cell's well: `W` × `H` at the foot of a cell `CW` wide.
fn well<const W: u32, const H: u32, const CW: u32>(rect: Rect, _s: &Style) -> Rect {
    let kk = rect.width() / CW as f32;
    Rect::from_min_size(
        pos2(
            rect.center().x - W as f32 * 0.5 * kk,
            rect.bottom() - H as f32 * kk,
        ),
        vec2(W as f32, H as f32) * kk,
    )
}

/// The feedback as its well writes it: its sign, a true minus.
pub fn fb_pill(v: f32, b: &mut String) {
    let _ = write!(b, "{}%", tube::Signed(v * 100.0));
}

/// The sensitivity: whole decibels.
fn sens_pill(v: f32, b: &mut String) {
    let _ = write!(b, "{}", tube::Signed(v));
    b.push_str(" dB");
}

const HERO_MARKS: [(usize, &str); 3] = [(0, "0"), (5, "5"), (10, "10")];
const FB_MARKS: [(usize, &str); 3] = [(0, "\u{2212}95"), (5, "0"), (10, "+95")];
const RATE_MARKS: [(usize, &str); 2] = [(0, "0.02"), (6, "10")];
const DIV_MARKS: [(usize, &str); 2] = [(0, "8/1"), (6, "1/32")];
const SPREAD_MARKS: [(usize, &str); 2] = [(0, "0\u{b0}"), (4, "180\u{b0}")];
const ATT_MARKS: [(usize, &str); 2] = [(0, "0.5"), (4, "100")];
const REL_MARKS: [(usize, &str); 2] = [(0, "10"), (4, "2k")];
const SENS_MARKS: [(usize, &str); 2] = [(0, "0"), (4, "48")];
const POS_MARKS: [(usize, &str); 3] = [(0, "0"), (5, "50"), (10, "100")];
const MIX_MARKS: [(usize, &str); 3] = [(0, "0"), (2, "50"), (4, "100")];
const OUT_MARKS: [(usize, &str); 1] = [(2, "0")];

/// A deck knob of the Sweep section at `cx`.
#[allow(clippy::too_many_arguments)]
fn sweep_knob(
    key: &'static str,
    label: &'static str,
    cx: f32,
    marks: &'static [(usize, &'static str)],
    ticks: usize,
) -> Knob {
    Knob {
        key,
        label,
        c: (cx, PY + 124.0),
        r: 30.0,
        label_y: PY + 62.0,
        label_size: 12.0,
        ticks,
        marks,
        from: Some(0.0),
        well: (PY + 176.0, 74.0, 22.0),
        value_size: 13.0,
        width: 100.0,
        value: well::<74, 22, 100>,
        on: true,
        why: "",
    }
}

/// The face's knobs, each with every gesture of the kit's cell: the two heroes, the
/// controls of the way the sweep is moved (only those), the plain delay, mix and output.
#[allow(clippy::too_many_arguments)]
fn knobs(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &FlexusInk,
    fs: &FlexusSettings,
    hits: &mut Hits,
) {
    let synced = modfx::synced(host);
    // The way the sweep is moved shows only its own: the others are not on the face.
    for r in [
        &mut hits.rate,
        &mut hits.spread,
        &mut hits.att,
        &mut hits.rel,
        &mut hits.sens,
        &mut hits.manual,
    ] {
        *r = Rect::NOTHING;
    }
    type Marks = &'static [(usize, &'static str)];
    let hero =
        |key: &'static str, label: &'static str, c: (f32, f32), marks: Marks, from: f32| Knob {
            key,
            label,
            c,
            r: 44.0,
            label_y: 84.0,
            label_size: 13.5,
            ticks: 11,
            marks,
            from: Some(from),
            well: (262.0, 96.0, 26.0),
            value_size: 15.0,
            width: 170.0,
            value: well::<96, 26, 170>,
            on: true,
            why: "",
        };
    let small = |key: &'static str,
                 label: &'static str,
                 cx: f32,
                 marks: Marks,
                 from: Option<f32>,
                 on: bool,
                 why: &'static str| Knob {
        key,
        label,
        c: (cx, PY + 124.0),
        r: 24.0,
        label_y: PY + 62.0,
        label_size: 12.0,
        ticks: 5,
        marks,
        from,
        well: (PY + 170.0, if key == "out" { 74.0 } else { 62.0 }, 22.0),
        value_size: 13.0,
        width: if key == "out" { 84.0 } else { 86.0 },
        value: if key == "out" {
            well::<74, 22, 84>
        } else {
            well::<62, 22, 86>
        },
        on,
        why,
    };
    let common = [
        hero("depth", "fx.flexus.depth", DEPTH_C, &HERO_MARKS, 0.0),
        hero("fb", "fx.flexus.fb", FB_C, &FB_MARKS, 0.5),
        small(
            "delay",
            "fx.flexus.delay",
            712.0,
            &[],
            Some(0.0),
            !fs.through_zero,
            "flexus.greyed.delay",
        ),
        Knob {
            key: "mix",
            label: "fx.flexus.mix",
            c: (838.0, PY + 128.0),
            r: 32.0,
            label_y: PY + 60.0,
            label_size: 12.0,
            ticks: 5,
            marks: &MIX_MARKS,
            from: Some(0.0),
            well: (PY + 182.0, 70.0, 22.0),
            value_size: 13.0,
            width: 96.0,
            value: well::<70, 22, 96>,
            on: true,
            why: "",
        },
        small(
            "out",
            "fx.flexus.out",
            934.0,
            &OUT_MARKS,
            Some(0.5),
            true,
            "",
        ),
    ];
    let (rate_key, rate_label, rate_marks): (_, _, &'static [(usize, &str)]) = if synced {
        ("div", "modfx.p.div", &DIV_MARKS)
    } else {
        ("rate", "modfx.p.rate", &RATE_MARKS)
    };
    let mut rate = sweep_knob(rate_key, rate_label, 236.0, rate_marks, 7);
    rate.well.0 = PY + 176.0;
    let mut spread = small(
        "spread",
        "modfx.p.spread",
        462.0,
        &SPREAD_MARKS,
        Some(0.0),
        true,
        "",
    );
    spread.width = 110.0;
    spread.value = well::<62, 22, 110>;
    let lfo = [rate, spread];
    let env = [
        sweep_knob("att", "fx.flexus.att", 250.0, &ATT_MARKS, 5),
        sweep_knob("rel", "fx.flexus.rel", 354.0, &REL_MARKS, 5),
        sweep_knob("sens", "fx.flexus.sens", 458.0, &SENS_MARKS, 5),
    ];
    let hand = [Knob {
        key: "manual",
        label: "fx.flexus.manual",
        // Six points lower than the board's: its «50» clear of its name.
        c: (348.0, PY + 134.0),
        r: 40.0,
        label_y: PY + 62.0,
        label_size: 12.0,
        ticks: 11,
        marks: &POS_MARKS,
        from: Some(0.0),
        well: (PY + 192.0, 84.0, 22.0),
        value_size: 14.0,
        width: 140.0,
        value: well::<84, 22, 140>,
        on: true,
        why: "",
    }];
    let mode: &[Knob] = match fs.mode {
        Mode::Lfo => &lfo,
        Mode::Envelope => &env,
        Mode::Manual => &hand,
    };
    for kn in common.iter().chain(mode) {
        let top = kn.label_y - 14.0;
        let bottom = kn.well.0 + kn.well.2;
        let r = m.r(kn.c.0 - kn.width * 0.5, top, kn.width, bottom - top);
        match kn.key {
            "depth" => hits.depth = r,
            "fb" => hits.fb = r,
            "delay" => hits.delay = r,
            "mix" => hits.mix = r,
            "out" => hits.out = r,
            "rate" | "div" => hits.rate = r,
            "spread" => hits.spread = r,
            "att" => hits.att = r,
            "rel" => hits.rel = r,
            "sens" => hits.sens = r,
            _ => hits.manual = r,
        }
        let pill: controls::Pill<'_> = match kn.key {
            "rate" => &modfx::hz_pill,
            "div" => &modfx::div_pill,
            "mix" | "manual" => &modfx::pct_pill,
            "spread" => &modfx::deg_pill,
            "fb" => &fb_pill,
            "sens" => &sens_pill,
            "out" => &modfx::db_pill,
            _ => &modfx::ms_pill,
        };
        let paint = |b: &mut Brush, rect: Rect, s: &Style, st: State, l: &CellLook<'_>| {
            cell(b, rect, s, st, l, p, m, kn);
        };
        let why = if kn.why.is_empty() {
            "modfx.greyed.mode"
        } else {
            kn.why
        };
        modfx::region_why(ui, r, kn.on, kn.label, why, |ui| {
            bd::knob(ui, s, host, kn.key, pill, r, kn.value, &paint);
        });
    }
}

/// A knob's cell as the board draws it: its name, the skirted knob, its readout in a well
/// (the plain delay, while through zero sets it, says so instead).
#[allow(clippy::too_many_arguments)]
fn cell(
    b: &mut Brush,
    rect: Rect,
    s: &Style,
    st: State,
    l: &CellLook<'_>,
    p: &FlexusInk,
    m: &Map,
    kn: &Knob,
) {
    let Some(kl) = bd::look(l) else {
        return;
    };
    let k = m.k;
    let dim = st.disabled;
    // The name at full contrast even while its knob recedes: it says what is there.
    label(
        b,
        s,
        m,
        p.label,
        kn.c.0,
        kn.label_y,
        kn.label_size,
        Src::Key(kn.label),
    );
    skirted(
        b, s, m, p, kn.c, kn.r, kl.value, kn.from, kn.ticks, kn.marks, dim,
    );
    let c = m.p(kn.c.0, kn.c.1);
    if (st.hovered || st.active) && !dim {
        b.circle_stroke(c, (kn.r + 0.5) * k, k, with_alpha(p.acc, 0.55));
    }
    if dim && kn.key == "delay" {
        let note = cond(11.5, p.dim, Weight::Medium);
        for (dy, key) in [(46.0, "face.flexus.set_by"), (62.0, "face.flexus.set_by_b")] {
            note.put(
                b,
                s,
                m,
                (kn.c.0, kn.c.1 + dy),
                kn.width + 20.0,
                Align2::CENTER_CENTER,
                Src::Key(key),
            );
        }
    } else {
        let wr = (kn.value)(rect, s);
        part::well(b, wr, 3.0 * k, p.well, p.well_edge, p.white, k);
        readout(b, s, m, p, wr, l.value, kn.value_size, dim);
    }
    bd::marks(b, c, (kn.r + 13.0) * k, s, st, l);
}

/// A bat toggle's lever (`SwitchShape::Bat`) as the board draws it: a hex nut lit from
/// above, the hole in it, a chrome lever toward angle `a` (screen radians), `len` board
/// points long (end-on: short), its ball tip.
fn lever(b: &mut Brush, m: &Map, p: &FlexusInk, c: Pos2, a: f32, len: f32) {
    let k = m.k;
    let mut hex = [Pos2::ZERO; 6];
    for (i, q) in hex.iter_mut().enumerate() {
        *q = part::at(c, 11.0 * k, (30.0 + 60.0 * i as f32).to_radians());
    }
    let (hi, lo) = (mix(p.nut, p.white, 0.4), mix(p.nut, p.black, 0.35));
    shaded_disc(b, c, &hex, |q| {
        mix(
            hi,
            lo,
            ((q.y - (c.y - 11.0 * k)) / (22.0 * k)).clamp(0.0, 1.0),
        )
    });
    let mut ring = [Pos2::ZERO; 7];
    ring[..6].copy_from_slice(&hex);
    ring[6] = hex[0];
    b.polyline(&ring, 0.6 * k, p.black);
    b.circle(c, 6.5 * k, Fill::V(p.nut_hi, p.nut_lo));
    let tip = part::at(c, len * k, a);
    b.segment(c, tip, 7.5 * k, with_alpha(p.black, 0.35), false);
    let n = Vec2::angled(a + 0.5 * PI) * 3.0 * k;
    let deep = mix(p.bat, p.black, 0.45);
    b.shaded_tri([c + n, tip + n, tip - n], [p.bat, deep, deep]);
    b.shaded_tri([c + n, tip - n, c - n], [p.bat, deep, p.bat]);
    b.circle(tip, 4.4 * k, Fill::V(p.white, mix(p.bat, p.black, 0.3)));
}

/// One place of a bat toggle: its word's key, its value, its help line's key.
type Place = (&'static str, f32, &'static str);

/// A bat toggle of `key` at `(cx, cy)` (board): vertical, its places' words stacked to its
/// right (`gap` apart); horizontal, either side. Each word is a key choosing its value (one
/// undo step), lit with a lamp when chosen; a click on the nut steps to the next place. The
/// words' rects into `words`; returns the nut's.
#[allow(clippy::too_many_arguments)]
fn bat(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &FlexusInk,
    key: &'static str,
    (cx, cy): (f32, f32),
    places: &[Place],
    horizontal: bool,
    words: &mut [Rect],
) -> Rect {
    let k = m.k;
    let v = host.spec().get(key);
    let n = places.len();
    let now = places
        .iter()
        .position(|(_, pv, _)| (pv - v).abs() < 0.5)
        .unwrap_or(0);
    let name = host
        .spec()
        .kind
        .param(key)
        .map_or("", |q| frame::tr(q.label_key));
    let fs = 12.0;
    for (i, (word, value, tip)) in places.iter().enumerate() {
        let on = i == now;
        let w = with_brush(ui.painter(), |b| {
            tube::text_w(
                b,
                s,
                m,
                &cond(fs, p.label, Weight::SemiBold),
                Src::Key(word),
            )
        });
        let (x0, y) = if horizontal {
            (if i == 0 { cx - 34.0 - w } else { cx + 34.0 }, cy)
        } else {
            (cx + 34.0, cy + (i as f32 - 1.0) * 26.0)
        };
        let hit = m.r(
            x0 - 4.0,
            y - 10.0,
            w + if horizontal { 8.0 } else { 26.0 },
            20.0,
        );
        let resp = ui.interact(hit, ui.id().with(("flexus-bat", key, i)), Sense::click());
        let label = frame::tr(word);
        resp.widget_info(|| {
            egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, on, label)
        });
        let st = State::of(&resp, false).lit(on);
        with_brush(ui.painter(), |b| {
            let ink = if on {
                p.acc_t
            } else if st.hovered {
                p.label
            } else {
                p.dim
            };
            cond(fs, ink, Weight::SemiBold).put(
                b,
                s,
                m,
                (x0, y + fs * 0.36),
                w + 4.0,
                Align2::LEFT_CENTER,
                Src::Key(word),
            );
            if on {
                let (lx, ly, lr) = if horizontal {
                    (x0 + w * 0.5, y - fs * 0.36 - 7.0, 2.6)
                } else {
                    (x0 - 4.0 + w + 12.0, y, 3.0)
                };
                b.circle(m.p(lx, ly), lr * k, Fill::Solid(p.acc));
            }
            if st.focused {
                crate::kit::focus_ring(b, hit, 3.0 * k, s);
            }
        });
        if let Some(slot) = words.get_mut(i) {
            *slot = hit;
        }
        // The ways the sweep is moved each answer to their own name (as Classic's keys do);
        // a switch's Off and On, to the switch's.
        let learn = if key == "mode" { label } else { name };
        let learnt = controls::stepped_offer(ui, s, host, key, learn, &resp);
        if resp.clicked() && !on && !learnt {
            host.set(key, *value, None);
        }
        if resp.hovered() {
            hint::set_text(ui.ctx(), label, frame::tr(tip), Caps::NONE);
        }
    }
    // The nut and its lever: a click steps to the next place.
    let c = m.p(cx, cy);
    let nut = Rect::from_center_size(c, Vec2::splat(30.0 * k));
    let resp = ui.interact(nut, ui.id().with(("flexus-nut", key)), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, name));
    let st = State::of(&resp, false);
    with_brush(ui.painter(), |b| {
        let (a, len) = if horizontal {
            (if now == 0 { PI + 0.35 } else { -0.35 }, 25.0)
        } else if n == 3 && now == 1 {
            (0.0, 6.0)
        } else {
            ([-0.75f32, 0.0, 0.75][now.min(2)], 25.0)
        };
        lever(b, m, p, c, a, len);
        if st.focused {
            crate::kit::focus_ring(b, nut, 15.0 * k, s);
        }
    });
    let learnt = controls::stepped_offer(ui, s, host, key, name, &resp);
    if resp.clicked() && !learnt {
        host.set(key, places[(now + 1) % n].1, None);
    }
    if resp.hovered() {
        hint::set_text(ui.ctx(), name, frame::tr(places[now].2), Caps::NONE);
    }
    nut
}

/// The shape keys: a sine and a triangle drawn on two square keys, the chosen one lit.
#[allow(clippy::too_many_arguments)]
fn shape_keys(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &FlexusInk,
    hits: &mut Hits,
) {
    let k = m.k;
    let (x, y, w, h) = (318.0, PY + 150.0, 84.0, 32.0);
    let kw = (w - 6.0) / 2.0;
    let chosen = host.spec().get("shape").round().clamp(0.0, 1.0) as usize;
    let name = host
        .spec()
        .kind
        .param("shape")
        .map_or("", |q| frame::tr(q.label_key));
    for i in 0..2 {
        let kx = x + i as f32 * (kw + 6.0);
        let r = m.r(kx, y, kw, h);
        hits.shapes[i] = r;
        let on = i == chosen;
        let resp = ui.interact(r, ui.id().with(("flexus-shape", i)), Sense::click());
        let word = frame::tr(modfx::SHAPE_KEYS[i]);
        resp.widget_info(|| {
            egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, on, word)
        });
        let st = State::of(&resp, false).lit(on);
        let learnt = controls::stepped_offer(ui, s, host, "shape", name, &resp);
        if resp.clicked() && !on && !learnt {
            host.set("shape", i as f32, None);
        }
        if resp.hovered() {
            hint::set_text(ui.ctx(), word, frame::tr("modfx.shape_tip"), Caps::NONE);
        }
        with_brush(ui.painter(), |b| {
            let (top, bottom) = if on {
                (mix(p.acc, p.white, 0.15), p.acc)
            } else if st.hovered {
                (mix(p.key, p.white, 0.14), mix(p.key, p.black, 0.12))
            } else {
                (mix(p.key, p.white, 0.08), mix(p.key, p.black, 0.2))
            };
            b.rrect(r, 4.0 * k, Fill::V(top, bottom));
            b.rrect_stroke(r, 4.0 * k, 0.8 * k, p.edge);
            let ink = if on { p.on_ink } else { p.label };
            let mut pts = [Pos2::ZERO; 41];
            for (j, q) in pts.iter_mut().enumerate() {
                let t = j as f32 / 40.0;
                let v = if i == 0 {
                    cantus_dsp::math::sin(2.0 * PI * t)
                } else {
                    let u = (t + 0.25).fract();
                    1.0 - 4.0 * (u - 0.5).abs()
                };
                *q = m.p(
                    kx + 9.0 + t * (kw - 18.0),
                    y + h * 0.5 - v * (h * 0.5 - 7.0),
                );
            }
            b.polyline(&pts, 1.8 * k, ink);
            if st.focused {
                crate::kit::focus_ring(b, r, 4.0 * k, s);
            }
        });
    }
}

/// The bat toggles (what moves the sweep, the clock, through zero, the wet's polarity) and
/// the shape keys.
#[allow(clippy::too_many_arguments)]
fn switches(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &FlexusInk,
    fs: &FlexusSettings,
    hits: &mut Hits,
) {
    let modes: [Place; 3] = [
        ("flexus.mode.0", 0.0, "flexus.words.0"),
        ("flexus.mode.1", 1.0, "flexus.words.1"),
        ("flexus.mode.2", 2.0, "flexus.words.2"),
    ];
    hits.mode_nut = bat(
        host,
        ui,
        s,
        m,
        p,
        "mode",
        (58.0, PY + 118.0),
        &modes,
        false,
        &mut hits.mode,
    );
    if fs.mode == Mode::Lfo {
        let clock: [Place; 2] = [
            ("modfx.sync.0", 0.0, "face.flexus.free_tip"),
            ("modfx.sync.1", 1.0, "face.flexus.sync_tip"),
        ];
        bat(
            host,
            ui,
            s,
            m,
            p,
            "sync",
            (360.0, PY + 96.0),
            &clock,
            true,
            &mut hits.clock,
        );
        shape_keys(host, ui, s, m, p, hits);
    } else {
        hits.clock = [Rect::NOTHING; 2];
        hits.shapes = [Rect::NOTHING; 2];
    }
    let tz: [Place; 2] = [
        ("face.flexus.off", 0.0, "face.flexus.tz_off_tip"),
        ("face.flexus.on", 1.0, "face.flexus.tz_on_tip"),
    ];
    bat(
        host,
        ui,
        s,
        m,
        p,
        "tz",
        (600.0, PY + 104.0),
        &tz,
        true,
        &mut hits.tz,
    );
    let inv: [Place; 2] = [
        ("face.flexus.off", 0.0, "face.flexus.invert_off_tip"),
        ("face.flexus.on", 1.0, "face.flexus.invert_on_tip"),
    ];
    bat(
        host,
        ui,
        s,
        m,
        p,
        "invert",
        (600.0, PY + 182.0),
        &inv,
        true,
        &mut hits.invert,
    );
}
