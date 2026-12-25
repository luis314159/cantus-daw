//! Cedo as **the recorder** (round 51, seventh batch; ADR 0190's way; the approved board
//! `docs/round51/faces7/cedo-A.png`, «Registrador»). On the bed in the colourway's finish,
//! the beam engine keeps its stand at the left, as tall as the glass beside it: the cam's
//! profile is the drawn shape, turned to the phase now; the beam, the bellows and the gauge
//! follow the amount ducked. The glass holds the shape over one cycle (in Sidechain the
//! envelope on each hit), its points and bends under the pointer, what is ducked now filled
//! up to the playhead and written beside it; in Lows and Highs the split's response under
//! it. Across the whole width under both, the recorder: the last four seconds of reduction
//! with each cycle's start (each note, each hit of the key). One deck of cards under the
//! bed: the trigger with its cycle, the band, the output with its depth; in Sidechain the
//! key's filter and the envelope beside them, two rows of smaller knobs.
//!
//! Every reading is today's telemetry (`cantus_engine::fx::cedo::t`); every curve the unit's
//! own law. The paper runs while the telemetry moves: when it stands still the recorder
//! holds and the face asks for no frame (ADR 0192). The cards of before stay as *Classic* in
//! the ⋯ menu (`unit_views`: `{"cedo": "classic"}`); the three bodies (Workshop, Locomotive,
//! Exhibition) are worn by both faces.

use super::super::board::{Map, Words};
use super::super::host::FxHost;
use super::super::{frame, modfx};
use super::display::Drawn;
use super::view::{Reading, View};
use super::{art, edit, plate, recorder_deck as deck, recorder_glass as glass, screen, State};
use crate::kit::color::{ensure_contrast_all, mix, with_alpha, Hsl};
use crate::kit::skin::boards::{CedoInk, CedoPal, CEDO_ROOMS};
use crate::kit::skin::{engines as pal, textures, CEDO_RECORDER};
use crate::kit::text::Src;
use crate::kit::{with_brush, Baked, Brush, Fill, Style};
use egui::{pos2, vec2, Align2, Color32, Rect};
use std::fmt::Write as _;

/// The window the board was drawn on.
pub const WINDOW: (f32, f32) = (1340.0, 900.0);
/// The engine's stand, the shape's glass and the recorder's (inside their frames), board.
const ENGINE: (f32, f32, f32, f32) = (92.0, 107.0, 376.0, 389.0);
pub(super) const GLASS: (f32, f32, f32, f32) = (592.0, 112.0, 718.0, 362.0);
pub(super) const PAPER: (f32, f32, f32, f32) = (32.0, 502.0, 1276.0, 116.0);
/// The bed and where the deck starts.
const BED: (f32, f32, f32, f32) = (8.0, 42.0, 1324.0, 592.0);
const DECK_Y: f32 = 640.0;
const FOOT: f32 = 876.0;

/// How long the telemetry may stand still before the face rests (a large buffer's blocks
/// come a few frames apart).
const STALE_S: f64 = 0.25;

/// Where each control was drawn last frame (tests point at them).
#[derive(Clone, Debug, Default)]
pub struct Hits {
    /// The knobs drawn, by key, in the deck's order.
    pub knobs: Vec<(&'static str, Rect)>,
    /// The trigger's keys: Sidechain, Tempo, MIDI.
    pub trigger: [Option<Rect>; 3],
    /// The key's keys in another host: off, its sidechain input.
    pub key: [Option<Rect>; 2],
    /// The words of the reduction now, on the glass.
    pub now: Option<Rect>,
}

impl Hits {
    pub fn knob(&self, key: &str) -> Option<Rect> {
        self.knobs.iter().find(|(k, _)| *k == key).map(|(_, r)| *r)
    }
}

/// What the face remembers between frames.
#[derive(Debug, Default)]
pub struct Recorder {
    pub hits: Hits,
    /// The last telemetry seen, bit for bit, and when it last moved (the context's clock).
    last: Option<[u32; 64]>,
    moved_at: Option<f64>,
    /// When the paper last ran.
    ran_at: Option<f64>,
    /// The bed, the frames, the glasses and the cards: drawn once, kept until they change.
    baked: Baked,
    baked_for: Option<(Rect, CedoInk, &'static str, bool)>,
}

fn bits(t: &[f32; 64]) -> [u32; 64] {
    t.map(f32::to_bits)
}

impl Recorder {
    /// The telemetry moves: frames wanted.
    pub fn live(&self) -> bool {
        self.moved_at.is_some()
    }

    /// Take `tel` as already seen (a still picture's telemetry never moves again).
    pub fn prime(&mut self, tel: &[f32; 64]) {
        self.last = Some(bits(tel));
    }

    /// Note this frame's telemetry at `now` (seconds).
    fn heard(&mut self, tel: &[f32; 64], now: f64) {
        let t = bits(tel);
        if self.last != Some(t) {
            // The first telemetry of a unit that never ran is all zeros: nothing moved.
            if self.last.is_some() || tel.iter().any(|v| *v != 0.0) {
                self.moved_at = Some(now);
            }
            self.last = Some(t);
        } else if self.moved_at.is_some_and(|a| now - a > STALE_S || now < a) {
            self.moved_at = None;
        }
    }

    /// Run the paper: a point a sixtieth of a second while the telemetry moves. A pause
    /// while the song played on (a sidechain nobody spoke into) is laid as it was, flat.
    fn run(&mut self, view: &mut View, was: Option<Reading>, r: &Reading, dt: f32, now: f64) {
        if !self.live() {
            return;
        }
        if let (Some(w), Some(at)) = (was, self.ran_at) {
            let gap = (now - at) as f32 - dt;
            if w.seen && w.playing && gap > STALE_S as f32 {
                view.update(&w, gap.min(4.0));
            }
        }
        view.update(r, dt);
        self.ran_at = Some(now);
    }
}

// ---- the inks --------------------------------------------------------------------------

/// The body the board is drawn in: Workshop's sheet and its surface's saturation.
const HOME: (&str, f32) = ("fx.cedo", 0.12);

/// The board's palette in the colourway worn: Workshop's as drawn; in the others every
/// green of the deck turns to the body's own tint and every cyan to its trace, the yellow
/// to its second voice, each at the board's lightness — and what is read keeps its contrast.
pub(super) fn paint(s: &Style) -> CedoInk {
    // The room from the theme as installed (Speculum's reason: the style a unit's frame
    // hands its body may carry a display's ground).
    let t = crate::kit::tokens::current();
    let mut p = CedoPal::pick(&CEDO_ROOMS, &t);
    let (Some(trace), Some(second)) = (s.skin.accent, s.skin.accent2) else {
        return p;
    };
    if s.skin.key == HOME.0 {
        return p;
    }
    let turn = |c: Color32, to: Hsl| {
        let h = Hsl::of(c);
        Hsl { h: to.h, ..h }.rgb()
    };
    let glass = trace.dark;
    for c in [
        &mut p.glass,
        &mut p.glass_hi,
        &mut p.grid,
        &mut p.grid_hi,
        &mut p.cyan,
        &mut p.cyan_hi,
        &mut p.g_ink,
        &mut p.g_dim,
        &mut p.acc,
        &mut p.key_on,
        &mut p.key_on_ink,
    ] {
        *c = turn(*c, glass);
    }
    p.yellow = second.dark.rgb();
    let tint = s.skin.surface;
    let rich = (tint.sat / HOME.1).clamp(1.0, 1.3);
    for c in [
        &mut p.plate,
        &mut p.edge,
        &mut p.label,
        &mut p.dim,
        &mut p.ink,
        &mut p.well,
        &mut p.well_edge,
        &mut p.body,
        &mut p.track,
        &mut p.rim,
        &mut p.key,
        &mut p.notch,
        &mut p.deck0,
        &mut p.deck1,
    ] {
        let h = Hsl::of(*c);
        *c = Hsl {
            h: tint.hue,
            s: (h.s * rich).min(1.0),
            l: h.l,
        }
        .rgb();
    }
    let plates = [mix(p.plate, p.white, 0.05), mix(p.plate, p.black, 0.06)];
    for c in [&mut p.label, &mut p.dim] {
        *c = ensure_contrast_all(*c, &plates, 4.6);
    }
    p.ink = ensure_contrast_all(p.ink, &[p.well], 4.6);
    p.dim = ensure_contrast_all(p.dim, &[plates[0], plates[1], p.well], 4.6);
    p.acc = ensure_contrast_all(p.acc, &plates, 3.1);
    p.key_on_ink =
        ensure_contrast_all(p.key_on_ink, &[p.key_on, mix(p.key_on, p.black, 0.12)], 4.6);
    let ground = [p.glass, p.glass_hi];
    p.cyan = ensure_contrast_all(p.cyan, &ground, 3.1);
    p.yellow = ensure_contrast_all(p.yellow, &ground, 3.1);
    p.g_dim = ensure_contrast_all(p.g_dim, &ground, 4.6);
    p
}

/// The words painted on the bed: the board's on its own enamel, held at 4.5:1 on the bed's
/// lightest part in the other bodies.
fn engraved(s: &Style, p: &CedoInk) -> Color32 {
    if s.skin.key == CEDO_RECORDER.key {
        p.engrave
    } else {
        plate::bed_word(s)
    }
}

/// The board's sans at `size` (its 500 is drawn with the regular: Plex Sans comes in two).
pub(super) fn sans(size: f32, color: Color32) -> Words {
    Words::new(size, color)
}

/// The board's mono (500).
pub(super) fn mono(size: f32, color: Color32) -> Words {
    let mut w = Words::new(size, color).mono_strong();
    w.size = size;
    w
}

/// The board's spaced capitals (600).
pub(super) fn caps(size: f32, color: Color32, track: f32) -> Words {
    Words::new(size, color).strong().caps(size * track)
}

/// The width of `src` set in `w`, in board points (as [`Words::put`] sets it).
pub(super) fn text_w(ctx: &egui::Context, s: &Style, m: &Map, w: &Words, src: Src<'_>) -> f32 {
    use crate::kit::text::{measure_face, Elide, Face, Policy, Text};
    let grow = w.size / w.role.size();
    let k = m.tk * s.t.text_scale * grow;
    let extra = (w.spacing / w.size - w.role.tracking() / w.role.size()) * 1000.0;
    let face = Face {
        letters: w.face,
        tracking_milli: extra.round() as i16,
        mono: w.mono,
    };
    let text = Text {
        src,
        role: w.role,
        caps: w.caps,
        align: Align2::CENTER_CENTER,
        policy: Policy::Elide(Elide::End),
        color: w.color,
    };
    measure_face(ctx, &text, k, face).x / m.k
}

/// `src` in `w` at board `(x, baseline)` in a box as wide as its words: a word of the board
/// that has its room, never cut. Returns its width, in board points.
pub(super) fn word(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    w: &Words,
    (x, y): (f32, f32),
    align: Align2,
    src: Src<'_>,
) -> f32 {
    let ctx = b.ctx().clone();
    let wide = text_w(&ctx, s, m, w, src);
    w.put(b, s, m, (x, y), wide + 4.0, align, src);
    wide
}

/// A reduction as printed: `0.0 dB`, `−3.2 dB`, `−∞ dB`; the figure alone.
pub(super) fn minus(db: f32, b: &mut String) {
    if db < 0.05 {
        b.push_str("0.0");
    } else if db >= cantus_dsp::cedo::DEPTH_INF - 0.1 {
        b.push_str("\u{2212}\u{221e}");
    } else {
        let _ = write!(b, "\u{2212}{db:.1}");
    }
}

// ---- the bed ---------------------------------------------------------------------------

/// What never moves: the bed in its finish, the two frames and their glasses, the deck and
/// its cards. Geometry only, kept as drawn.
fn covering(b: &mut Brush, s: &Style, m: &Map, p: &CedoInk, body: Rect, trig: usize) {
    let k = m.k;
    // The deck's ground reaches the body's edges whatever its shape.
    let split = m.p(0.0, DECK_Y).y;
    b.rect(
        Rect::from_min_max(body.min, pos2(body.right(), split)),
        Fill::Solid(p.deck0),
    );
    b.rect(
        Rect::from_min_max(pos2(body.left(), split), body.max),
        Fill::V(p.deck0, p.deck1),
    );
    let bed = m.r(BED.0, BED.1, BED.2, BED.3);
    plate::bed(b, s, bed);
    if art::finish(s).surface == pal::Surface::Hammered {
        // The board's fine speck over the beaten dimples, fainter behind the readouts'
        // names (a fleck as strong as elsewhere runs into their letters).
        let speck = |b: &mut Brush, r: Rect, a: f32| {
            textures::lay_rounded(b, r, 6.0 * k, textures::Tile::Speck, p.bed_speck, a);
        };
        let all = bed.shrink(2.0 * k);
        speck(b, all, 0.35);
        let head = m.p(330.0, 100.0);
        speck(b, Rect::from_min_max(all.min, head), 0.5);
        speck(
            b,
            Rect::from_min_max(pos2(all.left(), head.y), all.max),
            0.5,
        );
    }
    for ((x, y, w, h), t) in [(GLASS, 10.0), (PAPER, 8.0)] {
        let r = plate::frame_of(b, s, m.r(x - t, y - t, w + 2.0 * t, h + 2.0 * t), t * k);
        b.rrect(r, 3.0 * k, Fill::Solid(p.glass));
        b.radial(
            r.shrink(k),
            m.p(x + w * 0.5, y + h * 0.4),
            vec2(w, h) * (0.9 * k),
            &[(0.0, p.glass_hi), (1.0, p.glass)],
            12,
        );
        // The room's light across the glass, under what it draws.
        b.polygon(
            &[
                m.p(x + w * 0.62, y),
                m.p(x + w * 0.78, y),
                m.p(x + w * 0.52, y + h),
                m.p(x + w * 0.36, y + h),
            ],
            with_alpha(p.white, 0.025),
        );
    }
    for (x, y, w, h) in deck::cards(trig) {
        b.rrect(
            m.r(x, y + 2.0, w, h),
            6.0 * k,
            Fill::Solid(with_alpha(p.black, p.shade * 0.7)),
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
            with_alpha(p.white, if p.light { 0.8 } else { 0.08 }),
        );
    }
}

/// The cast nameplate at the bed's left: a brass oval with its beaded border, the maker's
/// name raised on it and the engine's kind beside. Returns its right edge (board).
fn nameplate(b: &mut Brush, s: &Style, m: &Map) -> f32 {
    let k = m.k;
    let f = art::finish(s);
    let c = art::c;
    let (x, y, h) = (40.0f32, 52.0f32, 42.0f32);
    let name = caps(20.0, c(f.brass.light), 0.06);
    let kind = caps(11.0, c(f.brass.light), 0.08);
    let ctx = b.ctx().clone();
    let nw = text_w(&ctx, s, m, &name, Src::Key("cedo.plate.name"));
    let kw = text_w(&ctx, s, m, &kind, Src::Key("cedo.plate.kind"));
    let line = x + 22.0 + nw + 13.0;
    let w = (line + 10.0 + kw + 24.0 - x).max(272.0);
    let r = m.r(x, y, w, h);
    art::shadow(
        b,
        r.expand(8.0 * k),
        r.center() + vec2(0.0, 3.0 * k),
        r.size() * 0.56,
        0.9,
    );
    let half = h * 0.5 * k;
    b.rrect(
        r,
        half,
        Fill::Stops(&[
            (0.0, c(f.brass.light)),
            (0.5, c(f.brass.mid)),
            (1.0, c(f.brass.dark)),
        ]),
    );
    let ground = r.shrink(5.0 * k);
    b.rrect(ground, half - 5.0 * k, Fill::Solid(c(f.name_ground)));
    b.rrect_stroke(ground, half - 5.0 * k, k, with_alpha(c(pal::SHADOW), 0.7));
    // The beading along the border's two sides, its ends bare.
    let n = ((w - 2.0 * h * 0.5) / 5.2) as usize;
    for i in 0..=n {
        let bx = x + h * 0.5 + i as f32 * (w - h) / n as f32;
        for (by, col) in [(y + 2.6, c(pal::GLINT)), (y + h - 2.6, c(f.brass.dark))] {
            b.circle(m.p(bx, by), 1.1 * k, Fill::Solid(with_alpha(col, 0.8)));
        }
    }
    for (w, x, y, key) in [
        (name, x + 22.0, y + 28.0, "cedo.plate.name"),
        (kind, line + 10.0, y + 25.0, "cedo.plate.kind"),
    ] {
        word(b, s, m, &w, (x, y), Align2::LEFT_CENTER, Src::Key(key));
    }
    b.vline(
        m.p(line, 0.0).x,
        m.p(0.0, y + 12.0).y,
        m.p(0.0, y + 30.0).y,
        k,
        c(f.brass.mid),
    );
    x + w
}

/// A readout flag whose right edge is at `right`: its name painted on the bed, its value
/// lit on a dark drum in a brass window at least `min_w` wide. Returns its rect (board: its
/// left edge and its width).
#[allow(clippy::too_many_arguments)]
fn flag(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &CedoInk,
    right: f32,
    name: &str,
    value: &str,
    min_w: f32,
) -> (f32, f32) {
    let k = m.k;
    let y = 61.0;
    let brass = art::finish(s).brass;
    let ctx = b.ctx().clone();
    let lit = mono(12.5, p.cyan_hi);
    let w = (text_w(&ctx, s, m, &lit, Src::Str(value)) + 18.0).max(min_w);
    let x = right - w;
    let win = m.r(x, y, w, 24.0);
    b.rrect(win.expand(0.7 * k), 3.6 * k, Fill::Solid(art::c(brass.mid)));
    b.rrect(win.shrink(0.7 * k), 2.6 * k, Fill::Solid(p.glass));
    lit.put(
        b,
        s,
        m,
        (x + w * 0.5, y + 16.5),
        w + 8.0,
        Align2::CENTER_CENTER,
        Src::Str(value),
    );
    let label = caps(11.0, engraved(s, p), 0.12);
    let nw = word(
        b,
        s,
        m,
        &label,
        (x - 8.0, y + 16.0),
        Align2::RIGHT_CENTER,
        Src::Str(name),
    );
    let left = x - 8.0 - nw;
    (left, right - left)
}

/// The readouts along the bed's top, right to left: the lamp that flashes on each hit, the
/// latency, the reduction now, the cycle (the key's level in Sidechain) and the trigger.
/// Returns the trigger's flag on screen: a click there steps it.
#[allow(clippy::too_many_arguments)]
fn flags(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &CedoInk,
    spec: &cantus_core::EffectSpec,
    now: &Reading,
    trig: usize,
    lamp: f32,
    min_x: f32,
) -> Option<Rect> {
    let mut x = 1312.0;
    let k = m.k;
    let lamp_word = ["face.cedo.lamp_hit", "cedo.lamp.beat", "cedo.lamp.note"][trig];
    plate::lamp(b, s, m.p(x - 9.0, 73.0), 6.0 * k, p.yellow, lamp);
    let label = caps(11.0, engraved(s, p), 0.12);
    let w = word(
        b,
        s,
        m,
        &label,
        (x - 25.0, 77.0),
        Align2::RIGHT_CENTER,
        Src::Key(lamp_word),
    );
    x -= 25.0 + w + 18.0;
    let sr = if now.seen { now.sample_rate } else { 48_000.0 }.max(1.0);
    let samples = if now.seen {
        now.latency
    } else {
        cantus_dsp::cedo::latency_for(&cantus_engine::fx::cedo::settings(spec), sr) as f32
    };
    let mut text = String::with_capacity(24);
    let _ = write!(text, "{:.1}\u{a0}ms", samples * 1_000.0 / sr);
    let (left, _) = flag(b, s, m, p, x, frame::tr("cedo.f.latency"), &text, 72.0);
    x = left - 18.0;
    text.clear();
    minus(if now.seen { now.gr } else { 0.0 }, &mut text);
    text.push_str("\u{a0}dB");
    let (left, _) = flag(b, s, m, p, x, frame::tr("cedo.f.reduction"), &text, 84.0);
    x = left - 18.0;
    text.clear();
    let (name, wide) = if trig == 0 {
        if now.seen && now.keyed && now.key_db > -95.0 {
            signed(now.key_db, &mut text);
            text.push_str("\u{a0}dB");
        } else {
            text.push_str(frame::tr("cedo.f.no_key"));
        }
        ("cedo.f.key", 84.0)
    } else {
        text.push_str(div_word(spec));
        let name = ["", "fx.cedo.div", "face.cedo.length"][trig];
        (name, 46.0)
    };
    let (left, _) = flag(b, s, m, p, x, frame::tr(name), &text, wide);
    x = left - 18.0;
    let value = frame::tr(super::TRIGGERS[trig]);
    let (left, w) = flag(b, s, m, p, x, frame::tr("fx.cedo.trig"), value, 70.0);
    (left > min_x).then(|| m.r(left, 59.0, w, 28.0))
}

/// The cycle's division as a word (`1/4`).
pub(super) fn div_word(spec: &cantus_core::EffectSpec) -> &'static str {
    let i = spec.get("div").round().clamp(0.0, 16.0) as usize;
    frame::tr(super::DIVS[i])
}

/// A level with its sign as printed: `−12.3`, `0.0`, `+1.4`.
pub(super) fn signed(v: f32, b: &mut String) {
    let r = (v * 10.0).round() / 10.0;
    let sign = match r {
        r if r < 0.0 => "\u{2212}",
        r if r > 0.0 => "+",
        _ => "",
    };
    let _ = write!(b, "{sign}{:.1}", r.abs());
}

// ---- the face --------------------------------------------------------------------------

/// Everything the recorder draws and reaches, in `body`.
#[allow(clippy::too_many_arguments)]
pub(super) fn body_ui(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    body: Rect,
    reading: &Reading,
    tel: &[f32; 64],
) {
    let m = Map::window_of(body, WINDOW.0, WINDOW.1);
    let s = modfx::body(s).scaled(m.k);
    let p = paint(&s);
    // The bed's own style: the engine and its fittings in the board's paint.
    let mut on_bed = s;
    if s.skin.key == HOME.0 {
        on_bed.skin = &CEDO_RECORDER;
    }
    let o = &on_bed;
    let spec = host.spec().clone();
    let trig = screen::trigger(&spec);
    let banded = screen::band(&spec) != 0;
    let (now, dt) = ui.input(|i| (i.time, i.stable_dt.min(0.1)));
    let mut face = std::mem::take(&mut st.recorder);
    let was = face.last.map(|b| Reading::of(&b.map(f32::from_bits)));
    face.heard(tel, now);
    face.run(&mut st.view, was, reading, dt, now);
    let rev = host.revision();
    if st.key.as_ref().is_none_or(|(r, _)| *r != rev) {
        st.key = Some((rev, host.key_source()));
    }
    // The shape as the engine plays it, and the split's own unit for its response.
    let mut pts = [cantus_dsp::fluctus::CurvePoint::default(); cantus_core::fx::cedo::MAX_POINTS];
    let np = cantus_engine::fx::cedo::shape_points(&spec, &mut pts);
    let mut curve = cantus_dsp::lapsus::Curve::flat(0.0);
    curve.set(&pts[..np], 0.0, 1.0);
    if banded {
        let sr = host.sample_rate().max(8_000.0);
        st.split
            .get_or_insert_with(|| super::Split::new(sr))
            .follow(&spec);
    }
    let place = glass::place(banded, trig);
    st.display = Some(m.r(BED.0, BED.1, BED.2, BED.3));
    // What never moves is made once: again when the window, the room, the body or the
    // trigger (its cards) change.
    let sheet = (body, p, s.skin.key, trig == 0);
    with_brush(&ui.painter_at(body), |b| {
        if face.baked_for != Some(sheet) || !b.replay(&face.baked) {
            face.baked = b.record(|b| covering(b, o, &m, &p, body, trig));
            face.baked_for = Some(sheet);
        }
    });
    let feed = glass::Feed {
        spec: &spec,
        curve: &curve,
        now: reading,
        view: &st.view,
        split: if banded {
            st.split.as_ref().map(|x| x.dsp())
        } else {
            None
        },
        trig,
        live: face.live(),
    };
    let engine_at = m.r(ENGINE.0, ENGINE.1, ENGINE.2, ENGINE.3);
    let lamp = if reading.seen {
        super::display::lamp_level(&st.view, trig)
    } else {
        0.0
    };
    let mut hits = std::mem::take(&mut face.hits);
    let shape = |u: f32| screen::amount_at(&curve, u);
    let (split_word, trigger_flag) = with_brush(&ui.painter_at(body), |b| {
        let right = nameplate(b, o, &m);
        let flag = flags(b, o, &m, &p, &spec, reading, trig, lamp, right);
        super::engine::draw(b, o, engine_at, &feed.pose(&shape, lamp));
        let (split_word, now) = glass::show(b, &s, &m, &p, &place, &feed);
        hits.now = now;
        glass::paper(b, &s, &m, &p, &place, &feed);
        (split_word, flag)
    });
    let drawn = Drawn {
        screen: place.layout(&m),
        split_word,
        trigger_flag,
        gauge: super::engine::gauge_rect(engine_at, true),
    };
    st.drawn = Some(drawn);
    edit::display(host, st, ui, &s, &drawn);
    deck::show(host, st, ui, &s, &m, &p, trig, &mut hits);
    face.hits = hits;
    st.recorder = face;
}

/// The deck's band on the board: its top and its foot.
pub(super) const DECK: (f32, f32) = (DECK_Y, FOOT);
