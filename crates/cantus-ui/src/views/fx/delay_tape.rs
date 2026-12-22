//! Delay as **a tape echo** (round 51, ADR 0190's way; the approved board
//! `docs/round51/faces2/delay-A.png`, `tools/design/r51faces2/delay.py`): the screen is the
//! delay — the echoes on the bar's beat grid, the left lane over the right, each repeat drawn
//! as the hit it is, its highs smoothed a little more at every pass by the tone and its
//! colour cooling from coral to rust; the time and the feedback are handles on it, and what
//! is heard reads in a strip under the seconds. Below, an engraved deck: the note value as
//! the hero dial (its base printed round it, its feel in three keys beside), the clock on a
//! rocker, Feedback the second hero, Tone, Mix and the sides on a vertical rocker.
//!
//! Everything drawn follows from the parameters (the repeats' levels from the feedback, the
//! tone's loss per pass, the tail to −60 dB, the times from the note at the song's tempo or
//! the free time) — the model `delay_view` holds to the real unit — and, while sound plays,
//! from the unit's telemetry (`cantus_dsp::delay::tel`): the input's hit lights the dry
//! hit, each repeat glows with the input its time ago, and each lane's echo now reads on a
//! thin meter by its dB scale. At rest nothing moves (ADR 0192).
//!
//! The covering, the plate and the knobs are the unit's in every theme (`skin::boards`'s
//! three rooms); the screen stays a dark phosphor tube, and Night's phosphor blooms with the
//! kit's glow rings.

use super::super::board::{self as bd, Map, Readout, Words};
use super::super::controls::{self, Size};
use super::super::frame;
use super::super::host::FxHost;
use super::{echoes, note_name, pass_gain, repeats_heard, span_for, Echo, Side, REF_HZ};
use crate::kit::board::{self as part, ang, at};
use crate::kit::cell::CellLook;
use crate::kit::color::{mix, with_alpha};
use crate::kit::hint::{self, Caps};
use crate::kit::skin::boards::{DelayInk, DelayPal, DELAY_ROOMS};
use crate::kit::skin::textures::{self, Tile};
use crate::kit::skin::Weight;
use crate::kit::text::Src;
use crate::kit::{with_brush, Brush, Fill, State, Style};
use cantus_dsp::delay::{sync, tel, DelaySettings};
use cantus_dsp::math;
use egui::{pos2, vec2, Align2, Pos2, Rect, Sense};
use std::collections::VecDeque;
use std::fmt::Write as _;

/// Where each control was drawn last frame (tests point at them).
#[derive(Copy, Clone, Debug)]
pub struct Hits {
    /// The hero dial: the note value (synced) or the time (free).
    pub note: Rect,
    pub feedback: Rect,
    pub tone: Rect,
    pub mix: Rect,
    /// The clock's rocker: Free, Sync.
    pub clock: [Rect; 2],
    /// The feel keys: straight, dotted, triplet.
    pub feel: [Rect; 3],
    /// The sides' rocker: ping-pong, both.
    pub sides: [Rect; 2],
    /// The handles on the screen: the first repeat's time, the feedback on the decay.
    pub time_handle: Rect,
    pub fb_handle: Rect,
    /// The screen's glass.
    pub glass: Rect,
}

impl Default for Hits {
    fn default() -> Self {
        let n = Rect::NOTHING;
        Hits {
            note: n,
            feedback: n,
            tone: n,
            mix: n,
            clock: [n; 2],
            feel: [n; 3],
            sides: [n; 2],
            time_handle: n,
            fb_handle: n,
            glass: n,
        }
    }
}

/// Which handle a drag on the screen holds.
#[derive(Copy, Clone, Debug, PartialEq)]
enum Grip {
    Time,
    Feedback,
}

/// A drag on a handle: what it began from, and the span it holds still.
#[derive(Copy, Clone, Debug)]
struct Drag {
    grip: Grip,
    from: Pos2,
    time_ms: f32,
    feedback: f32,
    span: f32,
    gesture: u64,
}

/// What the tape echo remembers between frames.
#[derive(Debug, Default)]
pub struct Tape {
    pub hits: Hits,
    /// Words with numbers are written here (no allocation once it has grown).
    buf: String,
    /// The repeats drawn last frame (kept, so a frame allocates none).
    list: Vec<Echo>,
    /// The input's level heard lately, from the telemetry: (the window's clock, level).
    heard: VecDeque<(f64, f32)>,
    /// The telemetry's block count last frame, and when it last moved.
    blocks: f32,
    moved_at: Option<f64>,
    drag: Option<Drag>,
    gesture: u64,
    /// Data drawn on the screen this frame (board rects): the chips keep off it.
    taken: Vec<Rect>,
    /// A demo's input levels, one a frame up to now, laid against the window's clock at
    /// the next frame (`demo_feed`).
    demo: Vec<f32>,
    /// A demo's moment, held: the pictures' clock runs on (a quarter second a frame) while
    /// what was heard stays as it was fed, until the first block of a real engine.
    pinned: Option<f64>,
}

impl Tape {
    /// Whether the face shows sound heard lately (the engine's blocks, or a demo's).
    pub fn hearing(&self) -> bool {
        self.moved_at.is_some()
    }
}

/// What a playing engine would have fed the face, for screenshots with no engine: the real
/// unit run on a phrase of four eighth notes in frames of a sixtieth of a second, its
/// telemetry read after each — the input's level kept frame by frame and the last reading
/// injected, the last note a moment ago, so the repeats glow as they leave.
pub fn demo_feed(app: &mut crate::app::CantusApp) {
    use super::super::modfx;
    let Some(spec) = modfx::open_spec(app) else {
        return;
    };
    const SR: f32 = 48_000.0;
    let bpm = modfx::demo_tempo();
    let mut d = cantus_dsp::delay::StereoDelay::new(SR);
    d.set(&super::settings(&spec));
    d.set_tempo(bpm, false);
    d.reset();
    let eighth = (30.0 / bpm) as f32;
    let frame = (SR / 60.0) as usize;
    let n = (SR * 1.15) as usize;
    let (mut l, mut r) = (vec![0.0f32; frame], vec![0.0f32; frame]);
    let mut t = [0.0f32; 64];
    let mut levels = Vec::with_capacity(n / frame + 1);
    let mut at = 0;
    while at < n {
        let len = frame.min(n - at);
        for (i, (a, b)) in l[..len].iter_mut().zip(&mut r[..len]).enumerate() {
            let s = (at + i) as f32 / SR;
            let note = (s / eighth).floor();
            let x = s - note * eighth;
            let v = if note < 4.0 {
                0.7 * math::exp(-x * 18.0) * math::sin(std::f32::consts::TAU * 330.0 * s)
            } else {
                0.0
            };
            (*a, *b) = (v, v);
        }
        d.process(&mut l[..len], &mut r[..len]);
        d.telemetry(&mut t);
        levels.push(t[tel::IN]);
        at += len;
    }
    // The last reading is the injected one: the frame takes it as now.
    levels.pop();
    app.fx.injected = Some(t);
    app.fx.delay.tape.demo = levels;
}

/// After this long with no block from the engine, what was heard is forgotten.
const STALE_S: f64 = 0.5;
/// Seconds of the input's level kept: the longest span the screen shows.
const KEEP_S: f64 = 16.5;

/// The screen's glass on the board.
const GLASS: (f32, f32, f32, f32) = (24.0, 55.0, 952.0, 280.0);
/// The deck's plate on the board.
const PLATE: (f32, f32, f32, f32) = (14.0, 356.0, 972.0, 250.0);
/// A burst's width on the board (a repeat drawn as the hit it is).
const BURST_W: f32 = 30.0;
/// The dB the lanes show: 0 at the top, −60 at the centre line.
const RANGE_DB: f32 = 60.0;
/// The tone's loss (dB at 8 kHz) at which a repeat has cooled all the way to rust.
const COOL_DB: f32 = 35.0;

/// The screen's geometry on the board: the plot's ends, its rulers, the lanes.
#[derive(Copy, Clone, Debug)]
struct Geo {
    gx0: f32,
    gx1: f32,
    top: f32,
    bot: f32,
    mid: f32,
    lane: f32,
    span: f32,
}

impl Geo {
    fn new(span: f32) -> Geo {
        let (x, y, w, h) = GLASS;
        let (top, bot) = (y + 30.0, y + h - 26.0 - 30.0);
        Geo {
            gx0: x + 56.0,
            gx1: x + w - 18.0,
            top,
            bot,
            mid: (top + bot) * 0.5,
            lane: (bot - top) * 0.5 - 8.0,
            span: span.max(1e-3),
        }
    }

    /// A time (seconds) across the plot.
    fn x(&self, t: f32) -> f32 {
        self.gx0 + (self.gx1 - self.gx0) * (t / self.span)
    }

    /// The time (seconds) at board x.
    fn t(&self, x: f32) -> f32 {
        (x - self.gx0) / (self.gx1 - self.gx0).max(1.0) * self.span
    }

    /// A level's height in its lane on the dB scale (0 dB the lane's top, −60 dB nothing).
    fn h(&self, level: f32) -> f32 {
        if level <= 0.0 {
            return 0.0;
        }
        let db = 20.0 * math::log10(level);
        self.lane * (1.0 + db / RANGE_DB).clamp(0.0, 1.0)
    }

    /// The level whose height is `h` (the inverse of [`Geo::h`]).
    fn level(&self, h: f32) -> f32 {
        let f = (h / self.lane).clamp(0.0, 1.0);
        if f <= 0.0 {
            return 0.0;
        }
        math::powf(10.0, (f - 1.0) * RANGE_DB / 20.0)
    }
}

/// A repeat's colour: coral cooling to rust as the tone takes its highs (`bright`: what is
/// left of them at 8 kHz).
fn cooled(p: &DelayInk, bright: f32) -> egui::Color32 {
    let loss = -20.0 * math::log10(bright.max(1e-6));
    mix(p.coral, p.rust, (loss / COOL_DB).clamp(0.0, 1.0))
}

/// A hit's glow for a level heard: 0 under −48 dB, 1 at full scale.
fn glow_of(level: f32) -> f32 {
    if level <= 0.0 {
        return 0.0;
    }
    ((20.0 * math::log10(level) + 48.0) / 48.0).clamp(0.0, 1.0)
}

/// Everything the tape echo draws and reaches, in `body`. Returns whether anything on it
/// moves with the sound this frame (the window then asks for the next).
pub(super) fn body_ui(
    host: &mut dyn FxHost,
    st: &mut super::State,
    ui: &mut egui::Ui,
    s: &Style,
    body: Rect,
    tel: &[f32; 64],
) -> bool {
    let m = Map::window(body);
    let s = s.scaled(m.k);
    let p = DelayPal::pick(&DELAY_ROOMS, &crate::kit::tokens::current());
    let bpm = super::bpm_of(host);
    let ds = super::heard_at(host.spec(), bpm);
    let sr = host.sample_rate().max(1.0);
    let now = ui.input(|i| i.time);
    let bar = transport_bar(host);
    let tape = &mut st.tape;
    if !tape.demo.is_empty() {
        let n = tape.demo.len();
        for (i, v) in tape.demo.drain(..).enumerate() {
            tape.heard.push_back((now - (n - i) as f64 / 60.0, v));
        }
        tape.pinned = Some(now);
    } else if tape.pinned.is_some() && tape.blocks > 0.0 && tel[tel::BLOCKS] != tape.blocks {
        tape.pinned = None;
    }
    let now = tape.pinned.unwrap_or(now);
    let fresh = take_telemetry(tape, tel, now);
    let span = tape.drag.map_or_else(|| span_for(ds.time_ms), |d| d.span);
    let geo = Geo::new(span);
    let (gx, gy, gw, gh) = GLASS;
    let glass = m.r(gx, gy, gw, gh);
    tape.hits.glass = glass;
    st.display = Some(glass);
    // The handles first, so the picture shows where a drag has got to.
    handles(host, ui, &s, &m, tape, &geo, &ds, bpm);
    let ds = super::heard_at(host.spec(), bpm);
    let mut list = std::mem::take(&mut tape.list);
    echoes(&ds, sr, geo.span, &mut list);
    with_brush(&ui.painter_at(body), |b| {
        b.rect(b.snap_rect(body), Fill::Solid(p.tolex0));
        let (speck, a) = if p.light {
            (p.white, 0.12)
        } else {
            (p.tolex1, 0.4)
        };
        textures::lay(b, body, Tile::TolexFine, speck, a);
        tube(b, &m, &p);
    });
    let mut lit = false;
    with_brush(&ui.painter_at(glass), |b| {
        rulers(b, &s, &m, &p, &geo, &ds, (bpm, bar), &mut tape.buf);
        lit = echoes_drawn(b, &s, &m, &p, &geo, &ds, &list, tape, tel, fresh, now, sr);
        chips(b, &s, &m, &p, &geo, &ds, tape);
        strip(b, &s, &m, &p, &ds, sr, &mut tape.buf);
    });
    tape.list = list;
    with_brush(&ui.painter_at(body), |b| {
        deck(b, &s, &m, &p, host.spec().get("sync") >= 0.5)
    });
    dials(host, ui, &s, &m, &p, &mut tape.hits, bpm);
    clock(host, ui, &s, &m, &p, &mut tape.hits, bpm);
    feel(host, ui, &s, &m, &p, &mut tape.hits);
    sides(host, ui, &s, &m, &p, &mut tape.hits);
    fresh && lit
}

/// The telemetry's news: the input's level kept against the window's clock while blocks
/// come, forgotten a moment after they stop. Whether a block came since the last frame.
fn take_telemetry(tape: &mut Tape, tel: &[f32; 64], now: f64) -> bool {
    let blocks = tel[tel::BLOCKS];
    let fresh = blocks > 0.0 && blocks != tape.blocks;
    if fresh {
        tape.blocks = blocks;
        tape.moved_at = Some(now);
        tape.heard.push_back((now, tel[tel::IN]));
        while tape.heard.front().is_some_and(|(t, _)| now - *t > KEEP_S) {
            tape.heard.pop_front();
        }
    } else if tape.moved_at.is_some_and(|t| now - t > STALE_S) {
        tape.heard.clear();
        tape.moved_at = None;
    }
    fresh
}

/// The input's level heard `ago` seconds before `now` (0 when nothing was heard then).
fn heard_at(tape: &Tape, now: f64, ago: f64) -> f32 {
    let when = now - ago;
    let i = tape.heard.partition_point(|(t, _)| *t <= when);
    if i == 0 {
        return 0.0;
    }
    let (t, v) = tape.heard[i - 1];
    // A frame's reading stands for the frame after it, not for longer.
    if when - t > 0.1 {
        0.0
    } else {
        v
    }
}

/// The song's bar: beats per bar (quarter notes).
fn transport_bar(host: &dyn FxHost) -> f32 {
    let t = host.transport();
    let beats = t.ticks_per_bar as f32 / cantus_core::PPQ as f32;
    if beats.is_finite() && beats >= 1.0 {
        beats
    } else {
        4.0
    }
}

/// The phosphor tube's window: a nickel trim (the knobs' metal) round a deep black bezel,
/// the glass with rounded corners, its centre a little lit, one soft reflection.
fn tube(b: &mut Brush, m: &Map, p: &DelayInk) {
    let k = m.k;
    let (x, y, w, h) = GLASS;
    let trim = m.r(x - 9.0, y - 9.0, w + 18.0, h + 18.0);
    b.rrect_soft(
        trim.translate(vec2(0.0, 3.0 * k)),
        m.s(12.0),
        Fill::Solid(with_alpha(p.black, 0.5)),
        3.0 * k,
    );
    b.rrect(
        trim,
        m.s(12.0),
        Fill::Stops(&[(0.0, p.trim0), (0.45, p.nickel1), (1.0, p.trim2)]),
    );
    b.rrect(
        m.r(x - 6.5, y - 6.5, w + 13.0, h + 13.0),
        m.s(10.0),
        Fill::V(p.bezel1, p.bezel_deep),
    );
    b.rrect(
        m.r(x - 1.5, y - 1.5, w + 3.0, h + 3.0),
        m.s(9.0),
        Fill::Solid(p.black),
    );
    let glass = m.r(x, y, w, h);
    b.rrect(glass, m.s(8.0), Fill::Solid(p.screen));
    b.radial(
        glass.shrink(3.0 * k),
        m.p(x + w * 0.5, y + h * 0.45),
        vec2(w * 0.75, h * 0.75) * k,
        &[(0.0, p.glass_hi), (1.0, p.screen)],
        16,
    );
    b.rrect(
        m.r(x + 6.0, y + 3.0, w - 12.0, h * 0.16),
        m.s(6.0),
        Fill::V(with_alpha(p.white, 0.06), with_alpha(p.white, 0.0)),
    );
}

/// The rulers: the bar's beats over the lanes (bar.beat above, the bar lines brighter),
/// the note's own steps as short ticks, the seconds under them, the lanes' centre and dB
/// lines, the lane names and the dB gutter.
#[allow(clippy::too_many_arguments)]
fn rulers(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &DelayInk,
    g: &Geo,
    ds: &DelaySettings,
    (bpm, bar): (f64, f32),
    buf: &mut String,
) {
    let k = m.k;
    let (x, y, w, _) = GLASS;
    let (top, bot) = (m.p(0.0, g.top).y, m.p(0.0, g.bot).y);
    // The beats at the song's tempo, every one while they stand 60 points apart, else
    // every second, every bar, every two bars…
    let beat_s = (60.0 / sync::tempo_or_default(bpm)) as f32;
    let per_bar = bar.round().max(1.0) as usize;
    let px_per_beat = (g.gx1 - g.gx0) * beat_s / g.span;
    let mut step = 1usize;
    for cand in [
        1usize,
        2,
        per_bar,
        2 * per_bar,
        4 * per_bar,
        8 * per_bar,
        16 * per_bar,
    ] {
        step = cand;
        if px_per_beat * cand as f32 >= 60.0 {
            break;
        }
    }
    let ruler = Words::new(11.0, p.ph_dim).mono();
    let mut i = 0usize;
    loop {
        let at = i as f32 * beat_s;
        if at > g.span + 1e-4 || i > 4096 {
            break;
        }
        let bx = g.x(at);
        let c = if i.is_multiple_of(per_bar) {
            p.grid_hi
        } else {
            p.grid
        };
        b.vline(b.snap_mid(m.p(bx, 0.0).x), top, bot, k, c);
        if bx + 12.0 < x + w - 4.0 {
            buf.clear();
            let _ = write!(buf, "{}.{}", i / per_bar + 1, i % per_bar + 1);
            ruler.put(
                b,
                s,
                m,
                (bx, y + 19.0),
                40.0,
                Align2::CENTER_CENTER,
                Src::Str(buf),
            );
        }
        i += step;
    }
    Words::new(11.0, p.ph_dim).strong().caps(0.0).put(
        b,
        s,
        m,
        (x + 7.0, y + 19.0),
        44.0,
        Align2::LEFT_CENTER,
        Src::Key("face.delay.beat"),
    );
    // The note's own steps: a short tick at each repeat's time.
    let t = ds.time_ms.max(1.0) / 1000.0;
    let mut n = 1;
    while n as f32 * t <= g.span + 1e-4 && n <= 64 {
        let tx = b.snap_mid(m.p(g.x(n as f32 * t), 0.0).x);
        b.vline(
            tx,
            m.p(0.0, g.top + 4.0).y,
            m.p(0.0, g.top + 10.0).y,
            k,
            p.ph_dim,
        );
        n += 1;
    }
    // The seconds under the lanes, at a round step.
    let step_s = second_step(g.span);
    let mut j = 0;
    loop {
        let at = j as f32 * step_s;
        if at > g.span + 1e-4 || j > 64 {
            break;
        }
        buf.clear();
        write_seconds(buf, at, step_s);
        ruler.put(
            b,
            s,
            m,
            (g.x(at), g.bot + 17.0),
            60.0,
            Align2::CENTER_CENTER,
            Src::Str(buf),
        );
        j += 1;
    }
    // The strip's rule, the lanes' centre and their −20 and −40 dB lines.
    b.hline(
        m.p(x + 10.0, 0.0).x,
        m.p(x + w - 10.0, 0.0).x,
        b.snap_mid(m.p(0.0, g.bot + 28.0).y),
        k,
        p.grid_hi,
    );
    let (l, r) = (m.p(g.gx0, 0.0).x, m.p(g.gx1, 0.0).x);
    b.hline(l, r, m.p(0.0, g.mid).y, 1.2 * k, p.grid_hi);
    for sign in [-1.0f32, 1.0] {
        for db in [-20.0f32, -40.0] {
            let yy = b.snap_mid(m.p(0.0, g.mid + sign * g.lane * (1.0 + db / RANGE_DB)).y);
            b.dashed(&[pos2(l, yy), pos2(r, yy)], k, p.grid, 2.0 * k, 4.0 * k);
        }
    }
    let lane = Words::new(13.0, p.ph_ink).strong();
    for (key, sign) in [("delay.lane.left", -1.0f32), ("delay.lane.right", 1.0)] {
        let at = (x + 14.0, g.mid + sign * g.lane * 0.5 + 5.0);
        lane.put(b, s, m, at, 24.0, Align2::CENTER_CENTER, Src::Key(key));
    }
    for sign in [-1.0f32, 1.0] {
        for (db, word) in [(0.0f32, "0"), (-20.0, "\u{2212}20"), (-40.0, "\u{2212}40")] {
            let yy = g.mid + sign * g.lane * (1.0 + db / RANGE_DB) + 3.5;
            ruler.put(
                b,
                s,
                m,
                (g.gx0 - 6.0, yy),
                30.0,
                Align2::RIGHT_CENTER,
                Src::Str(word),
            );
        }
    }
    Words::new(11.0, p.ph_dim).weight(Weight::Medium).put(
        b,
        s,
        m,
        (g.gx0 - 6.0, g.mid + 3.5),
        30.0,
        Align2::RIGHT_CENTER,
        Src::Str("dB"),
    );
}

/// The seconds ruler's step: the roundest that puts at most six and a half across.
fn second_step(span: f32) -> f32 {
    const STEPS: [f32; 22] = [
        0.001, 0.002, 0.0025, 0.005, 0.01, 0.02, 0.025, 0.05, 0.1, 0.2, 0.25, 0.5, 1.0, 2.0, 2.5,
        5.0, 10.0, 20.0, 25.0, 50.0, 100.0, 200.0,
    ];
    STEPS
        .into_iter()
        .find(|st| span / st <= 6.5)
        .unwrap_or(200.0)
}

/// A seconds label: «0», «0.5 s», «2.5 s», or milliseconds under a tenth of a second.
fn write_seconds(buf: &mut String, at: f32, step: f32) {
    if at <= 0.0 {
        buf.push('0');
    } else if step < 0.1 {
        let ms = at * 1000.0;
        if (ms - ms.round()).abs() < 1e-3 {
            let _ = write!(buf, "{ms:.0} ms");
        } else {
            let _ = write!(buf, "{ms:.1} ms");
        }
    } else if (step * 10.0 - (step * 10.0).round()).abs() > 1e-3 {
        let _ = write!(buf, "{at:.2} s");
    } else {
        let _ = write!(buf, "{at:.1} s");
    }
}

/// `words`' natural width on the board, in points (its letters as [`Words::put`] sets them).
fn width(b: &Brush, s: &Style, m: &Map, words: &Words, src: Src<'_>) -> f32 {
    use crate::kit::text::{self as ktext, Elide, Face, Policy, Text};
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

/// One hit as the screen draws it: a burst at board x `xb` rising `hh` from the centre
/// (up, or down into the right lane), its fine ripple — its highs — weighted by `hf` (what
/// the tone left of them), its body filled faintly, its stem and head. `bloom`: Night's
/// phosphor reach (points), 0 elsewhere.
#[allow(clippy::too_many_arguments)]
fn burst(
    b: &mut Brush,
    m: &Map,
    g: &Geo,
    xb: f32,
    hh: f32,
    up: bool,
    hf: f32,
    col: egui::Color32,
    alpha: f32,
    bloom: f32,
) {
    const N: usize = 49;
    let k = m.k;
    let sign = if up { -1.0 } else { 1.0 };
    let mut pts = [Pos2::ZERO; N];
    for (i, q) in pts.iter_mut().enumerate() {
        let t = i as f32 / (N - 1) as f32;
        let env = math::exp(-t * 4.2);
        let slow = math::sin(std::f32::consts::TAU * 2.2 * t).abs();
        let fast = math::sin(std::f32::consts::TAU * 9.5 * t + 0.4).abs();
        let rip = 0.62 + 0.38 * slow * (1.0 - hf) + 0.38 * hf * fast;
        *q = m.p(xb + t * BURST_W, g.mid + sign * hh * env * rip);
    }
    let base = m.p(0.0, g.mid).y;
    b.area(&pts, base, with_alpha(col, 0.30 * alpha));
    let head = m.p(xb, g.mid + sign * hh);
    let foot = m.p(xb, g.mid);
    if bloom > 0.0 {
        b.glow_polyline(
            &pts,
            1.3 * k,
            with_alpha(col, alpha),
            with_alpha(col, 0.22),
            bloom * k,
        );
        b.glow_polyline(
            &[foot, head],
            2.2 * k,
            with_alpha(col, alpha),
            with_alpha(col, 0.25),
            bloom * k,
        );
        crate::kit::light::glow(b, head, (4.0 + 2.5 * bloom) * k, col, 0.45 * alpha);
    } else {
        b.polyline(&pts, 1.3 * k, with_alpha(col, alpha));
        b.segment(foot, head, 2.2 * k, with_alpha(col, alpha), false);
    }
    b.dot(head, 2.8 * k, with_alpha(col, alpha));
}

/// The echoes: the feedback's decay through both lanes, the dry hit and each repeat as the
/// hit it is; while sound plays each glows with what it carries, and each lane's echo now
/// reads on a meter by its dB scale. Returns whether anything glows with the sound.
#[allow(clippy::too_many_arguments)]
fn echoes_drawn(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &DelayInk,
    g: &Geo,
    ds: &DelaySettings,
    list: &[Echo],
    tape: &mut Tape,
    tel: &[f32; 64],
    fresh: bool,
    now: f64,
    _sr: f32,
) -> bool {
    let k = m.k;
    let bloom = p.glow;
    tape.taken.clear();
    let fb = ds.feedback.clamp(0.0, 0.98);
    let t = ds.time_ms.max(1.0) / 1000.0;
    // The feedback's decay through the repeats' heads, both lanes.
    if fb > 0.0 && g.span > t {
        const N: usize = 121;
        let mut up = [Pos2::ZERO; N];
        let mut dn = [Pos2::ZERO; N];
        for i in 0..N {
            let at = t + (g.span - t) * i as f32 / (N - 1) as f32;
            let hh = g.h(math::powf(fb, at / t - 1.0));
            let xb = g.x(at);
            up[i] = m.p(xb, g.mid - hh);
            dn[i] = m.p(xb, g.mid + hh);
            for yy in [g.mid - hh, g.mid + hh] {
                tape.taken
                    .push(Rect::from_center_size(pos2(xb, yy), vec2(1.0, 1.0)));
            }
        }
        let c = with_alpha(p.coral, 0.65);
        for line in [&up, &dn] {
            if bloom > 0.0 {
                b.glow_polyline(line, 1.1 * k, c, with_alpha(p.coral, 0.14), bloom * k);
            } else {
                b.polyline(line, 1.1 * k, c);
            }
        }
    }
    let live = tape.moved_at.is_some();
    let mut lit = false;
    // The dry hit, in both lanes: the sound itself, lit by the input now.
    let dry_x = g.x(0.0);
    let heard_now = if live { tel[tel::IN] } else { 0.0 };
    let gl = glow_of(heard_now);
    lit |= gl > 0.0 && fresh;
    for up in [true, false] {
        let sign = if up { -1.0 } else { 1.0 };
        if gl > 0.0 {
            let head = m.p(dry_x, g.mid + sign * g.lane);
            crate::kit::light::glow(b, head, (8.0 + 10.0 * gl) * k, p.dry, 0.2 + 0.6 * gl);
        }
        burst(b, m, g, dry_x, g.lane, up, 1.0, p.dry, 0.9, bloom);
    }
    tape.taken.push(Rect::from_min_size(
        pos2(dry_x - 4.0, g.mid - g.lane - 4.0),
        vec2(BURST_W + 8.0, 2.0 * g.lane + 8.0),
    ));
    let dry_word = Words::new(11.0, p.ph_ink).strong().caps(0.88);
    let dry_at = (dry_x + 34.0, g.mid - g.lane + 10.0);
    dry_word.put(
        b,
        s,
        m,
        dry_at,
        60.0,
        Align2::LEFT_CENTER,
        Src::Key("face.delay.dry"),
    );
    let dw = width(b, s, m, &dry_word, Src::Key("face.delay.dry"));
    tape.taken.push(Rect::from_min_size(
        pos2(dry_at.0, dry_at.1 - 11.0),
        vec2(dw, 14.0),
    ));
    // The repeats, each as the hit it is, cooling as the tone takes its highs.
    for e in list {
        let xb = g.x(e.at);
        let hh = g.h(e.level);
        let col = cooled(p, e.bright);
        let glow = if live {
            glow_of(heard_at(tape, now, f64::from(e.at)) * e.level)
        } else {
            0.0
        };
        lit |= glow > 0.0 && fresh;
        for (up, on) in [(true, e.side != Side::Right), (false, e.side != Side::Left)] {
            if !on {
                continue;
            }
            let sign = if up { -1.0 } else { 1.0 };
            if glow > 0.0 {
                let head = m.p(xb, g.mid + sign * hh);
                crate::kit::light::glow(b, head, (8.0 + 10.0 * glow) * k, col, 0.2 + 0.6 * glow);
            }
            burst(b, m, g, xb, hh, up, e.bright, col, 1.0, bloom);
            // What the burst covers, column by column as it decays (a chip may sit above its
            // tail, as the board's Time reading does).
            for (x0, x1) in [
                (-4.0, 4.0),
                (4.0, 12.0),
                (12.0, 20.0),
                (20.0, BURST_W + 2.0),
            ] {
                let tall = hh * math::exp(-4.2 * (x0 / BURST_W).max(0.0)) + 4.0;
                let top = if up { g.mid - tall } else { g.mid };
                tape.taken
                    .push(Rect::from_min_size(pos2(xb + x0, top), vec2(x1 - x0, tall)));
            }
        }
    }
    // Each lane's echo now, on a thin meter beside its dB scale (while sound plays).
    if live {
        for (slot, sign) in [(tel::ECHO_L, -1.0f32), (tel::ECHO_R, 1.0)] {
            let hh = g.h(tel[slot]);
            if hh < 0.5 {
                continue;
            }
            lit |= fresh;
            let (a, z) = (m.p(46.5, g.mid), m.p(46.5, g.mid + sign * hh));
            if bloom > 0.0 {
                b.glow_polyline(
                    &[a, z],
                    3.0 * k,
                    p.coral,
                    with_alpha(p.coral, 0.25),
                    bloom * k,
                );
            } else {
                b.segment(a, z, 3.0 * k, p.coral, false);
            }
        }
    }
    lit
}

/// Where the two handles sit on the board: the first repeat's head (its time), and the
/// decay at the third repeat in the upper lane (the feedback: it falls by it twice there).
fn handle_spots(g: &Geo, ds: &DelaySettings) -> ((f32, f32), (f32, f32)) {
    let t = ds.time_ms.max(1.0) / 1000.0;
    let fb = ds.feedback.clamp(0.0, 0.98);
    let time = (g.x(t).min(g.gx1), g.mid - g.lane);
    let feed = (g.x(3.0 * t).min(g.gx1), g.mid - g.h(fb * fb));
    (time, feed)
}

/// The nearest note value to `ms` at `bpm` with the feel `feel` (the deck's split: a drag
/// moves the base, the keys keep the feel).
fn nearest_base(ms: f32, bpm: f64, feel: usize) -> usize {
    let ms = f64::from(ms.max(0.1));
    (0..9)
        .map(|base| 3 * base + feel)
        .min_by(|a, b| {
            let d = |i: &usize| math::ln(f64::from(super::synced_ms(*i, bpm)) / ms).abs();
            d(a).total_cmp(&d(b))
        })
        .unwrap_or(sync::DEFAULT_NOTE)
}

/// The screen's two handles as controls: the time across (a note value with the song's
/// clock), the feedback up and down; one undo step a drag, Shift fine, a double-click the
/// default.
#[allow(clippy::too_many_arguments)]
fn handles(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    _s: &Style,
    m: &Map,
    tape: &mut Tape,
    g: &Geo,
    ds: &DelaySettings,
    bpm: f64,
) {
    let (tc, fc) = handle_spots(g, ds);
    let spec = host.spec().clone();
    let def = |key: &str| spec.kind.param(key).map_or(0.0, |i| i.default);
    for (grip, c) in [(Grip::Feedback, fc), (Grip::Time, tc)] {
        let r = m.r(c.0 - 12.0, c.1 - 12.0, 24.0, 24.0);
        let id = ui.id().with(("delay-tape-handle", grip as u8));
        let resp = ui.interact(r, id, Sense::click_and_drag());
        match grip {
            Grip::Time => tape.hits.time_handle = r,
            Grip::Feedback => tape.hits.fb_handle = r,
        }
        let (name, how) = match grip {
            Grip::Time => ("face.delay.time_handle", "face.delay.time_how"),
            Grip::Feedback => ("face.delay.fb_handle", "face.delay.fb_how"),
        };
        resp.widget_info(|| {
            egui::WidgetInfo::labeled(egui::WidgetType::Slider, true, frame::tr(name))
        });
        if resp.drag_started() {
            let from = ui
                .input(|i| i.pointer.press_origin())
                .or(resp.interact_pointer_pos());
            if let Some(from) = from {
                tape.gesture += 1;
                tape.drag = Some(Drag {
                    grip,
                    from,
                    time_ms: ds.time_ms,
                    feedback: ds.feedback,
                    span: g.span,
                    gesture: tape.gesture,
                });
            }
        }
        if let (Some(d), Some(at), true) = (tape.drag, resp.interact_pointer_pos(), resp.dragged())
        {
            if d.grip == grip {
                let rate = if ui.input(|i| i.modifiers.shift) {
                    0.2
                } else {
                    1.0
                };
                drag_to(host, m, g, &d, at, rate, ds, bpm);
            }
        }
        if resp.drag_stopped() && tape.drag.is_some_and(|d| d.grip == grip) {
            tape.drag = None;
            host.end_gesture();
        }
        if resp.double_clicked() {
            match grip {
                Grip::Time => {
                    let key = if ds.sync { "note" } else { "time_ms" };
                    host.apply(&[(key, Some(def(key)))], "cmd.delay_echoes", None);
                }
                Grip::Feedback => {
                    let v = def("feedback");
                    host.apply(&[("feedback", Some(v))], "cmd.delay_echoes", None);
                }
            }
        }
        if resp.hovered() || tape.drag.is_some_and(|d| d.grip == grip) {
            hint::set_text(ui.ctx(), frame::tr(name), frame::tr(how), Caps::NONE);
        }
    }
}

/// A handle dragged to `at` (screen): the time follows the pointer across, the feedback
/// the decay's height up and down; `rate` 0.2 with Shift.
#[allow(clippy::too_many_arguments)]
fn drag_to(
    host: &mut dyn FxHost,
    m: &Map,
    g: &Geo,
    d: &Drag,
    at: Pos2,
    rate: f32,
    ds: &DelaySettings,
    bpm: f64,
) {
    match d.grip {
        Grip::Time => {
            let x = g.x(d.time_ms / 1000.0) + (at.x - d.from.x) / m.k * rate;
            let ms = (g.t(x) * 1000.0).clamp(1.0, 2_000.0);
            let ms = (ms * 10.0).round() / 10.0;
            if ds.sync {
                let note = nearest_base(ms, bpm, ds.note % 3);
                if note != ds.note {
                    host.apply(
                        &[("note", Some(note as f32))],
                        "cmd.delay_echoes",
                        Some(d.gesture),
                    );
                }
            } else if ms != ds.time_ms {
                host.apply(
                    &[("time_ms", Some(ms))],
                    "cmd.delay_echoes",
                    Some(d.gesture),
                );
            }
        }
        Grip::Feedback => {
            let f0 = d.feedback.clamp(0.0, 0.95);
            let h = g.h(f0 * f0) + (d.from.y - at.y) / m.k * rate;
            let fb = g.level(h).sqrt().clamp(0.0, 0.95);
            let fb = (fb * 1000.0).round() / 1000.0;
            if fb != ds.feedback {
                host.apply(
                    &[("feedback", Some(fb))],
                    "cmd.delay_echoes",
                    Some(d.gesture),
                );
            }
        }
    }
}

/// The first candidate place for a chip `w` × `h` (board) inside `area` that keeps off the
/// data drawn and off `other`; the first candidate held inside the area when none does.
fn place(cands: &[(f32, f32)], w: f32, h: f32, taken: &[Rect], area: Rect, other: Rect) -> Rect {
    let free = |r: Rect| {
        area.contains_rect(r)
            && !taken.iter().any(|t| t.intersects(r.expand(2.0)))
            && !other.intersects(r.expand(4.0))
    };
    for &(x, y) in cands {
        let r = Rect::from_min_size(pos2(x, y), vec2(w, h));
        if free(r) {
            return r;
        }
    }
    let (x, y) = cands[0];
    let x = x.clamp(area.left(), (area.right() - w).max(area.left()));
    let y = y.clamp(area.top(), (area.bottom() - h).max(area.top()));
    Rect::from_min_size(pos2(x, y), vec2(w, h))
}

/// The handles drawn over the echoes, and their readings in chips under the decay with a
/// leader from each handle: the time (its note and milliseconds) and the feedback.
#[allow(clippy::too_many_arguments)]
fn chips(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &DelayInk,
    g: &Geo,
    ds: &DelaySettings,
    tape: &mut Tape,
) {
    let k = m.k;
    let (tc, fc) = handle_spots(g, ds);
    let hot = |grip: Grip| tape.drag.is_some_and(|d| d.grip == grip);
    // The time: the first repeat's head, white in a coral ring with its halo.
    let halo = if hot(Grip::Time) { 0.45 } else { 0.25 };
    b.dot(m.p(tc.0, tc.1), 8.0 * k, with_alpha(p.coral, halo));
    b.dot(m.p(tc.0, tc.1), 5.5 * k, p.white);
    b.circle_stroke(m.p(tc.0, tc.1), 5.5 * k, 2.0 * k, p.coral);
    // The feedback: a ring on the decay.
    if hot(Grip::Feedback) {
        b.dot(m.p(fc.0, fc.1), 8.0 * k, with_alpha(p.white, 0.2));
    }
    b.dot(m.p(fc.0, fc.1), 5.5 * k, p.screen);
    b.circle_stroke(m.p(fc.0, fc.1), 5.5 * k, 2.0 * k, p.white);
    for c in [tc, fc] {
        tape.taken
            .push(Rect::from_center_size(pos2(c.0, c.1), vec2(18.0, 18.0)));
    }
    let (x, _, w, _) = GLASS;
    let area = Rect::from_min_max(
        pos2(g.gx0 + 2.0, g.top + 12.0),
        pos2(x + w - 8.0, g.bot - 2.0),
    );
    let label = Words::new(11.0, p.ph_dim).strong().caps(0.88);
    let value = Words::new(11.5, p.ph_ink).mono();
    // The time's words: the note and its milliseconds (synced), or the milliseconds.
    let mut buf = std::mem::take(&mut tape.buf);
    buf.clear();
    if ds.sync {
        // No-break spaces: a value's first space parts its number from its unit (the kit's
        // text), and the note is no unit — «1/8D · 375» then «ms».
        let _ = write!(buf, "{}\u{a0}\u{b7}\u{a0}", note_name(ds.note));
    }
    controls::write_readout(ds.time_ms, "ms", &mut buf);
    let lw = width(b, s, m, &label, Src::Key("face.delay.time"));
    let vw = width(b, s, m, &value, Src::Str(&buf));
    let cw = (8.0 + lw + 14.0 + vw + 8.0).max(152.0);
    let cands = [
        (tc.0 + 14.0, tc.1 + 24.0),
        (tc.0 + 14.0, tc.1 + 50.0),
        (tc.0 + 14.0, tc.1 + 76.0),
        (tc.0 - 14.0 - cw, tc.1 + 24.0),
        (tc.0 + 40.0, tc.1 + 4.0),
    ];
    let tr = place(&cands, cw, 22.0, &tape.taken, area, Rect::NOTHING);
    chip(
        b,
        s,
        m,
        p,
        tc,
        tr,
        &label,
        Src::Key("face.delay.time"),
        &value,
        &buf,
    );
    // The feedback's words.
    buf.clear();
    let _ = write!(buf, "{:.0} %", ds.feedback * 100.0);
    let lw = width(b, s, m, &label, Src::Key("face.delay.feedback"));
    let vw = width(b, s, m, &value, Src::Str(&buf));
    let cw = (8.0 + lw + 14.0 + vw + 8.0).max(136.0);
    let cands = [
        (fc.0 + 42.0, fc.1 + 25.0),
        (fc.0 + 42.0, fc.1 + 50.0),
        (fc.0 + 42.0, fc.1 - 47.0),
        (fc.0 - 42.0 - cw, fc.1 + 25.0),
        (fc.0 + 42.0, fc.1 + 75.0),
        (fc.0 - 42.0 - cw, fc.1 - 47.0),
    ];
    let fr = place(&cands, cw, 22.0, &tape.taken, area, tr);
    chip(
        b,
        s,
        m,
        p,
        fc,
        fr,
        &label,
        Src::Key("face.delay.feedback"),
        &value,
        &buf,
    );
    tape.buf = buf;
}

/// A reading in a chip at `r` (board) with a leader from its handle at `from`.
#[allow(clippy::too_many_arguments)]
fn chip(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &DelayInk,
    from: (f32, f32),
    r: Rect,
    label: &Words,
    name: Src<'_>,
    value: &Words,
    text: &str,
) {
    let k = m.k;
    let to = pos2(
        from.0.clamp(r.left() + 6.0, r.right() - 6.0),
        if r.top() >= from.1 {
            r.top()
        } else {
            r.bottom()
        },
    );
    let dir = (to - pos2(from.0, from.1)).normalized();
    let start = pos2(from.0, from.1) + dir * 6.5;
    b.segment(m.p(start.x, start.y), m.p(to.x, to.y), k, p.ph_dim, false);
    let rect = m.r(r.left(), r.top(), r.width(), r.height());
    b.rrect(rect, m.s(3.0), Fill::Solid(p.chip));
    b.rrect_stroke(rect, m.s(3.0), k, p.grid_hi);
    let base = r.top() + 15.0;
    label.put(
        b,
        s,
        m,
        (r.left() + 8.0, base),
        r.width(),
        Align2::LEFT_CENTER,
        name,
    );
    value.put(
        b,
        s,
        m,
        (r.right() - 8.0, base),
        r.width(),
        Align2::RIGHT_CENTER,
        Src::Str(text),
    );
}

/// What is heard, in one row under the seconds inside the glass: the repeats heard to
/// −60 dB, the tail they make, the tone's loss per repeat at 8 kHz, and the colours'
/// legend (or, at a mix of 0, that only the dry sound passes).
fn strip(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &DelayInk,
    ds: &DelaySettings,
    sr: f32,
    buf: &mut String,
) {
    let (x, y, w, h) = GLASS;
    let yy = y + h - 12.0;
    let label = Words::new(11.0, p.ph_dim).strong().caps(0.66);
    let value = Words::new(11.5, p.ph_ink).mono();
    let n = repeats_heard(ds.feedback);
    let loss = 20.0 * math::log10(pass_gain(ds.tone_hz, sr, REF_HZ).max(1e-6));
    let mut xx = x + 16.0;
    for (i, key) in [
        "face.delay.strip.repeats",
        "face.delay.strip.tail",
        "face.delay.strip.tone",
    ]
    .into_iter()
    .enumerate()
    {
        buf.clear();
        match i {
            0 => {
                let _ = write!(buf, "{n}");
            }
            1 => controls::write_readout(n as f32 * ds.time_ms, "ms", buf),
            _ => {
                let mut db = String::new();
                let sign = if loss < -0.05 { "\u{2212}" } else { "" };
                let _ = write!(db, "{sign}{:.1} dB", loss.abs());
                buf.push_str(&crate::i18n::tf("delay.heard.at", &[("db", &db)]));
            }
        }
        let kw = width(b, s, m, &label, Src::Key(key));
        label.put(
            b,
            s,
            m,
            (xx, yy),
            kw + 4.0,
            Align2::LEFT_CENTER,
            Src::Key(key),
        );
        let vw = width(b, s, m, &value, Src::Str(buf));
        value.put(
            b,
            s,
            m,
            (xx + kw + 8.0, yy),
            vw + 4.0,
            Align2::LEFT_CENTER,
            Src::Str(buf),
        );
        xx += kw + 8.0 + vw + 30.0;
    }
    buf.clear();
    let legend = Words::new(11.0, p.ph_ink).weight(Weight::Medium);
    if ds.mix <= 0.0 {
        buf.push_str(frame::tr("delay.idle"));
    } else {
        let mut hz = String::new();
        controls::write_readout(ds.tone_hz, "Hz", &mut hz);
        buf.push_str(&crate::i18n::tf("face.delay.legend", &[("hz", &hz)]));
    }
    let lw = width(b, s, m, &legend, Src::Str(buf));
    let lx = x + w - 16.0 - lw;
    legend.put(
        b,
        s,
        m,
        (lx, yy),
        lw + 4.0,
        Align2::LEFT_CENTER,
        Src::Str(buf),
    );
    if ds.mix > 0.0 {
        let sw = m.r(lx - 56.0, yy - 9.0, 46.0, 8.0);
        b.rrect(sw, m.s(2.0), Fill::Solid(p.coral));
        b.hrect(
            sw.shrink2(vec2(m.s(2.0), 0.0)),
            &[(0.0, p.coral), (1.0, p.rust)],
        );
        b.rrect(
            Rect::from_min_max(pos2(sw.right() - m.s(4.0), sw.top()), sw.max),
            m.s(2.0),
            Fill::Solid(p.rust),
        );
    }
}

/// An engraved section name over `w` from `x`, printed rules either side of it.
#[allow(clippy::too_many_arguments)]
fn engraved(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &DelayInk,
    x: f32,
    y: f32,
    w: f32,
    key: &'static str,
) {
    let words = Words::label(12.0, p.engrave);
    let tw = width(b, s, m, &words, Src::Key(key));
    let cx = x + w * 0.5;
    words.put(
        b,
        s,
        m,
        (cx, y + 4.0),
        w - 40.0,
        Align2::CENTER_CENTER,
        Src::Key(key),
    );
    let yy = b.snap_mid(m.p(0.0, y).y);
    let k = m.k;
    b.hline(
        m.p(x, 0.0).x,
        m.p(cx - tw * 0.5 - 10.0, 0.0).x,
        yy,
        k,
        p.rule,
    );
    b.hline(
        m.p(cx + tw * 0.5 + 10.0, 0.0).x,
        m.p(x + w, 0.0).x,
        yy,
        k,
        p.rule,
    );
}

/// The engraved deck: its shadow, its plate, its lit top edge and screws, the three
/// sections' names and the rules between them, the captions that do not move.
fn deck(b: &mut Brush, s: &Style, m: &Map, p: &DelayInk, synced: bool) {
    let k = m.k;
    let (px, py, pw, ph) = PLATE;
    let r = m.r(px, py, pw, ph);
    b.rrect(
        r.translate(vec2(0.0, 2.0 * k)),
        m.s(6.0),
        Fill::Solid(with_alpha(p.black, p.shade)),
    );
    b.rrect(
        r,
        m.s(6.0),
        Fill::V(mix(p.plate, p.white, 0.05), mix(p.plate, p.black, 0.08)),
    );
    b.rrect_stroke(r, m.s(6.0), k, p.plate_edge);
    b.hline(
        r.left() + m.s(6.0),
        r.right() - m.s(6.0),
        r.top() + m.s(1.0),
        0.8 * k,
        with_alpha(p.white, 0.08),
    );
    for (sx, sy) in [
        (px + 12.0, py + 12.0),
        (px + pw - 12.0, py + 12.0),
        (px + 12.0, py + ph - 12.0),
        (px + pw - 12.0, py + ph - 12.0),
    ] {
        part::screw(b, m.p(sx, sy), 4.2 * k, p.screw, p.white, p.black);
    }
    engraved(b, s, m, p, 34.0, py + 22.0, 392.0, "face.delay.sec.time");
    engraved(
        b,
        s,
        m,
        p,
        450.0,
        py + 22.0,
        290.0,
        "face.delay.sec.repeats",
    );
    engraved(b, s, m, p, 772.0, py + 22.0, 196.0, "face.delay.sec.output");
    for sx in [434.0, 756.0] {
        let x = b.snap_mid(m.p(sx, 0.0).x);
        b.vline(
            x,
            m.p(0.0, py + 40.0).y,
            m.p(0.0, py + ph - 20.0).y,
            k,
            p.rule,
        );
    }
    let cap = Words::new(11.5, p.label).strong().caps(1.38);
    let at = |x: f32, y: f32| (x, y);
    cap.put(
        b,
        s,
        m,
        at(222.0, py + 78.0),
        186.0,
        Align2::LEFT_CENTER,
        Src::Key("face.delay.clock"),
    );
    let feel = Words::new(11.5, if synced { p.label } else { p.dim })
        .strong()
        .caps(1.38);
    feel.put(
        b,
        s,
        m,
        at(222.0, py + 152.0),
        186.0,
        Align2::LEFT_CENTER,
        Src::Key("face.delay.feel"),
    );
    cap.put(
        b,
        s,
        m,
        at(922.0, py + 66.0),
        100.0,
        Align2::CENTER_CENTER,
        Src::Key("face.delay.sides"),
    );
}

/// A skirted knob (`KnobShape::Skirted`): a wide black skirt with its rims, `banded` a
/// brushed nickel band (FL's calm silver: every dial of 28 or more, as the board sets it), a bright index line, a fluted cap; the value's
/// arc in the accent from `arc` (none: no arc).
#[allow(clippy::too_many_arguments)]
fn skirted(
    b: &mut Brush,
    c: Pos2,
    r: f32,
    v: f32,
    arc: Option<f32>,
    banded: bool,
    p: &DelayInk,
    k: f32,
) {
    if let Some(from) = arc {
        if (v - from).abs() > 1e-3 {
            b.arc(
                c,
                r + 2.6 * k,
                ang(v.min(from)),
                ang(v.max(from)),
                2.6 * k,
                p.acc,
                true,
            );
        }
    }
    part::round_shadow(b, c, r, 3.0 * k, p.black, 0.6);
    let skirt = p.skirt;
    b.circle(
        c,
        r,
        Fill::V(mix(skirt, p.white, 0.16), mix(skirt, p.black, 0.4)),
    );
    b.circle_stroke(c, r - 0.8 * k, 0.7 * k, with_alpha(p.white, 0.12));
    b.circle_stroke(
        c,
        r - 1.6 * k,
        1.2 * k,
        with_alpha(mix(skirt, p.white, 0.32), 0.7),
    );
    // The silver index line, under the band and the cap as the board sets it.
    let a = ang(v);
    b.segment(
        at(c, r * 0.66, a),
        at(c, r - 2.0 * k, a),
        (r * 0.07).max(1.8 * k),
        p.index,
        false,
    );
    if banded {
        // The band's metal lit from above: light at the top, deep at the foot.
        const SLICES: usize = 36;
        let (rr, w) = (r * 0.86, r * 0.1);
        for i in 0..SLICES {
            let a0 = std::f32::consts::TAU * i as f32 / SLICES as f32;
            let a1 = std::f32::consts::TAU * (i + 1) as f32 / SLICES as f32;
            let t = 0.5 + 0.5 * math::sin(0.5 * (a0 + a1));
            let col = if t < 0.5 {
                mix(p.nickel0, p.nickel1, t * 2.0)
            } else {
                mix(p.nickel1, p.nickel2, t * 2.0 - 1.0)
            };
            b.arc(c, rr, a0, a1 + 0.01, w, col, false);
        }
    }
    // The fluted cap: eighteen lobes round a disc, lit from above as one piece.
    let cr = r * 0.7;
    let (lit_top, lit_foot) = (mix(skirt, p.white, 0.24), mix(skirt, p.black, 0.2));
    b.circle(c, cr * 0.93, Fill::V(lit_top, lit_foot));
    let half = std::f32::consts::PI / 18.0;
    for i in 0..18 {
        let ga = std::f32::consts::TAU * i as f32 / 18.0;
        let tip = at(c, cr, ga);
        let t = ((tip.y - (c.y - cr)) / (2.0 * cr)).clamp(0.0, 1.0);
        let lobe = [
            at(c, cr * 0.92, ga - half),
            tip,
            at(c, cr * 0.92, ga + half),
        ];
        b.polygon(&lobe, mix(lit_top, lit_foot, t));
    }
    let ir = cr * 0.8;
    b.circle(c, ir, Fill::Solid(skirt));
    let spot = c + vec2(-0.16 * ir, -0.32 * ir);
    b.radial(
        Rect::from_center_size(c, egui::Vec2::splat(ir * 2.0)),
        spot,
        egui::Vec2::splat(ir * 0.7),
        &[
            (0.0, mix(skirt, p.white, 0.2)),
            (1.0, with_alpha(skirt, 0.0)),
        ],
        12,
    );
}

/// A dial's printed scale on the plate round `c` (board) of radius `r`: the labelled marks
/// long with their words set out by their own width, the others short.
#[allow(clippy::too_many_arguments)]
fn scale(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &DelayInk,
    c: (f32, f32),
    r: f32,
    marks: &[(f32, &str)],
    minor: &[f32],
    fs: f32,
) {
    let k = m.k;
    let cc = m.p(c.0, c.1);
    let tick = |b: &mut Brush, v: f32, long: bool| {
        let a = ang(v);
        let (x1, w) = if long { (11.0, 1.3) } else { (8.0, 1.0) };
        b.segment(
            at(cc, (r + 5.0) * k, a),
            at(cc, (r + x1) * k, a),
            w * k,
            p.scale,
            false,
        );
    };
    for v in minor {
        tick(b, *v, false);
    }
    let words = Words::new(fs, p.scale).mono();
    for (v, label) in marks {
        tick(b, *v, true);
        let a = ang(*v);
        let (sn, cs) = math::sin_cos(a);
        let hw = 0.3 * fs * label.chars().count() as f32;
        let rr = r + 15.0 + cs.abs() * hw + sn.abs() * fs * 0.45;
        let (lx, ly) = (c.0 + rr * cs, c.1 + rr * sn);
        words.put(
            b,
            s,
            m,
            (lx, ly + fs * 0.36),
            2.0 * hw + 8.0,
            Align2::CENTER_CENTER,
            Src::Str(label),
        );
    }
}

/// A dial of the deck as its board draws it.
struct Dial<'a> {
    /// Its centre and its knob's radius (board).
    c: (f32, f32),
    r: f32,
    hero: bool,
    /// Its caption's key and baseline.
    caption: (&'static str, f32),
    /// Its well: top, width, the number's size.
    well: (f32, f32, f32),
    marks: &'a [(f32, &'a str)],
    minor: &'a [f32],
    /// The scale's words' size.
    fs: f32,
    /// Where the value's arc starts (none: no arc).
    arc: Option<f32>,
}

/// The heroes' cells: 148 × 196 from y 388; the small dials': 96 × 160 from y 408.
const HERO: (f32, f32, f32) = (148.0, 196.0, 388.0);
const SMALL: (f32, f32, f32) = (96.0, 160.0, 408.0);

impl Dial<'_> {
    /// Its cell on the board.
    fn cell(&self, m: &Map) -> Rect {
        let (w, h, top) = if self.hero { HERO } else { SMALL };
        m.r(self.c.0 - w * 0.5, top, w, h)
    }
}

/// A well under a dial, in its cell (`w` × `h` from `top` on the board; the well `ww` wide
/// at `wy`).
fn well_in(rect: Rect, (w, _, top): (f32, f32, f32), ww: f32, wy: f32) -> Rect {
    let kk = rect.width() / w;
    Rect::from_min_size(
        pos2(
            rect.center().x - ww * 0.5 * kk,
            rect.top() + (wy - top) * kk,
        ),
        vec2(ww, 22.0) * kk,
    )
}

fn note_value(rect: Rect, _s: &Style) -> Rect {
    well_in(rect, HERO, 104.0, 560.0)
}

fn fb_value(rect: Rect, _s: &Style) -> Rect {
    well_in(rect, HERO, 96.0, 560.0)
}

fn tone_value(rect: Rect, _s: &Style) -> Rect {
    well_in(rect, SMALL, 84.0, 542.0)
}

fn mix_value(rect: Rect, _s: &Style) -> Rect {
    well_in(rect, SMALL, 72.0, 542.0)
}

/// A dial drawn as the board draws it: its caption, its printed scale, the skirted knob,
/// its readout in a sunken well, and the marks every board knob carries.
#[allow(clippy::too_many_arguments)]
fn paint_dial(
    b: &mut Brush,
    rect: Rect,
    s: &Style,
    st: State,
    l: &CellLook<'_>,
    p: &DelayInk,
    m: &Map,
    d: &Dial<'_>,
    well: fn(Rect, &Style) -> Rect,
) {
    let Some(kl) = bd::look(l) else {
        return;
    };
    let k = m.k;
    let cap = Words::new(11.5, p.label).strong().caps(1.38);
    cap.put(
        b,
        s,
        m,
        (d.c.0, d.caption.1),
        180.0,
        Align2::CENTER_CENTER,
        Src::Key(d.caption.0),
    );
    scale(b, s, m, p, d.c, d.r, d.marks, d.minor, d.fs);
    let c = m.p(d.c.0, d.c.1);
    skirted(b, c, d.r * k, kl.value, d.arc, d.r >= 28.0, p, k);
    if st.hovered || st.active {
        b.circle_stroke(c, (d.r + 0.5) * k, k, with_alpha(p.acc, 0.55));
    }
    let w = well(rect, s);
    part::well(b, w, 3.0 * k, p.well, p.well_edge, p.white, k);
    let ink = Readout {
        value: p.ink,
        unit: p.dim,
        size: d.well.2,
        unit_size: 11.0,
    };
    bd::readout(b, s, m, w, w.center().x + 6.0 * k, l.value, &ink);
    bd::marks(b, c, (d.r + 13.0) * k, s, st, l);
}

/// A small dial's cell: its drawing, its parameter, its pill and its well.
type SmallDial<'a> = (
    &'a Dial<'a>,
    &'static str,
    controls::Pill<'a>,
    fn(Rect, &Style) -> Rect,
);

/// The base note values printed round the note dial (every second of the nine).
const BASES: [usize; 5] = [0, 2, 4, 6, 8];

/// The four dials: the note value (with the song's clock: its base, the feel kept) or the
/// time in milliseconds, Feedback, Tone and Mix.
#[allow(clippy::too_many_arguments)]
fn dials(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &DelayInk,
    hits: &mut Hits,
    _bpm: f64,
) {
    use super::super::modfx;
    let synced = host.spec().get("sync") >= 0.5;
    let base_marks = BASES.map(|i| (i as f32 / 8.0, note_name(3 * i)));
    let time_marks = [
        (0.0, "1"),
        (0.3029, "10"),
        (0.6058, "100"),
        (0.8176, "500"),
        (1.0, "2000"),
    ];
    let note = Dial {
        c: (112.0, 484.0),
        r: 46.0,
        hero: true,
        caption: (
            if synced {
                "fx.delay.note"
            } else {
                "fx.delay.time"
            },
            400.0,
        ),
        well: (560.0, 104.0, 14.0),
        marks: if synced { &base_marks } else { &time_marks },
        minor: if synced {
            &[0.125, 0.375, 0.625, 0.875]
        } else {
            &[0.1445, 0.4474, 0.7503, 0.9088]
        },
        fs: 11.0,
        arc: None,
    };
    let r = note.cell(m);
    hits.note = r;
    let paint = |b: &mut Brush, rect: Rect, s: &Style, st: State, l: &CellLook<'_>| {
        paint_dial(b, rect, s, st, l, p, m, &note, note_value);
    };
    if synced {
        note_dial(ui, s, host, r, &paint);
    } else {
        bd::knob(
            ui,
            s,
            host,
            "time_ms",
            &modfx::ms_pill,
            r,
            note_value,
            &paint,
        );
    }
    let fb_marks = [
        (0.0, "0"),
        (0.25 / 0.95, "25"),
        (0.5 / 0.95, "50"),
        (0.75 / 0.95, "75"),
        (1.0, "95"),
    ];
    let fb_minor = [
        0.125 / 0.95,
        0.3333 / 0.95,
        0.4167 / 0.95,
        0.5833 / 0.95,
        0.6667 / 0.95,
        0.85 / 0.95,
    ];
    let feedback = Dial {
        c: (540.0, 484.0),
        r: 46.0,
        hero: true,
        caption: ("fx.delay.feedback", 400.0),
        well: (560.0, 96.0, 14.0),
        marks: &fb_marks,
        minor: &fb_minor,
        fs: 11.0,
        arc: Some(0.0),
    };
    let tone = Dial {
        c: (676.0, 484.0),
        r: 28.0,
        hero: false,
        caption: ("fx.delay.tone", 422.0),
        well: (542.0, 84.0, 12.5),
        marks: &[(0.0, "200"), (1.0, "20k")],
        minor: &[1.0 / 6.0, 2.0 / 6.0, 3.0 / 6.0, 4.0 / 6.0, 5.0 / 6.0],
        fs: 11.0,
        arc: Some(1.0),
    };
    let mix_d = Dial {
        c: (822.0, 484.0),
        r: 28.0,
        hero: false,
        caption: ("fx.mix", 422.0),
        well: (542.0, 72.0, 12.5),
        marks: &[(0.0, "0"), (1.0, "100")],
        minor: &[0.25, 0.5, 0.75],
        fs: 11.0,
        arc: Some(0.0),
    };
    let cells: [SmallDial<'_>; 3] = [
        (&feedback, "feedback", &modfx::pct_pill, fb_value),
        (&tone, "tone_hz", &modfx::hz_pill, tone_value),
        (&mix_d, "mix", &modfx::pct_pill, mix_value),
    ];
    for (i, (d, key, pill, well)) in cells.into_iter().enumerate() {
        let r = d.cell(m);
        match i {
            0 => hits.feedback = r,
            1 => hits.tone = r,
            _ => hits.mix = r,
        }
        let paint = |b: &mut Brush, rect: Rect, s: &Style, st: State, l: &CellLook<'_>| {
            paint_dial(b, rect, s, st, l, p, m, d, well);
        };
        bd::knob(ui, s, host, key, pill, r, well, &paint);
    }
}

/// The note dial with the song's clock: a cell on the note's base (1/64 … 4/1, nine steps)
/// with every gesture of the kit's cell, written back as `note` = base × 3 + feel, the
/// feel kept — one undo step per gesture.
fn note_dial(ui: &mut egui::Ui, s: &Style, host: &mut dyn FxHost, r: Rect, paint: bd::Paint<'_>) {
    let spec = host.spec();
    let Some(info) = spec.param("note") else {
        return;
    };
    let note = sync::note_index(spec.get("note"));
    let (base, feel) = (note / 3, note % 3);
    let pill = move |v: f32, b: &mut String| {
        let base = (v.round().max(0.0) as usize).min(8);
        b.push_str(note_name(3 * base + feel));
    };
    let mut c = bd::at(ui, r);
    let out = controls::Cell::new(base as f32, 0.0..=8.0, (sync::DEFAULT_NOTE / 3) as f32)
        .stepped(true)
        .label(Src::Key(info.label_key))
        .name(frame::tr(info.label_key))
        .format(&pill)
        .size(Size::M)
        .face(controls::Face {
            size: r.size() / s.k,
            value: note_value,
            paint,
        })
        .show_in(&mut c, s, host, "note");
    if let Some(v) = out.changed {
        let base = (v.round().max(0.0) as usize).min(8);
        host.set("note", (3 * base + feel) as f32, Some("note"));
    }
    if out.done {
        host.end_gesture();
    }
}

/// A rocker's body and its paddle under the chosen half (`halves`: the two halves, board),
/// its top edge lit; hardware, dark in every theme.
fn rocker_body(b: &mut Brush, m: &Map, p: &DelayInk, body: Rect, paddle: Rect, radius: f32) {
    let k = m.k;
    let r = m.r(body.left(), body.top(), body.width(), body.height());
    b.rrect(r, m.s(radius), Fill::Solid(p.rock));
    b.rrect_stroke(r, m.s(radius), k, p.plate_edge);
    let pr = m.r(paddle.left(), paddle.top(), paddle.width(), paddle.height());
    b.rrect(pr, m.s(3.0), Fill::V(p.paddle0, p.paddle1));
    b.hline(
        pr.left() + m.s(3.0),
        pr.right() - m.s(3.0),
        pr.top() + m.s(1.2),
        0.8 * k,
        with_alpha(p.white, 0.25),
    );
}

/// One half of a rocker or one key as a control: its response, its screen-reader name, its
/// learn offer on `key`; whether it was clicked (and not learnt).
#[allow(clippy::too_many_arguments)]
fn press(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    r: Rect,
    id: impl std::hash::Hash + std::fmt::Debug,
    key: &str,
    word: &str,
    on: bool,
    tip: (&str, &str),
) -> (bool, State) {
    let resp = ui.interact(r, ui.id().with(id), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, on, word));
    let st = State::of(&resp, false).lit(on);
    let name = host
        .spec()
        .kind
        .param(key)
        .map_or("", |q| frame::tr(q.label_key));
    let learnt = controls::stepped_offer(ui, s, host, key, name, &resp);
    if resp.hovered() {
        hint::set_text(ui.ctx(), tip.0, tip.1, Caps::NONE);
    }
    (resp.clicked() && !learnt, st)
}

/// The clock on a rocker: Free and Sync side by side, the paddle under the one chosen.
/// Switching keeps what is heard (`set_sync`): on, the nearest note value; off, its time.
#[allow(clippy::too_many_arguments)]
fn clock(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &DelayInk,
    hits: &mut Hits,
    bpm: f64,
) {
    let synced = host.spec().get("sync") >= 0.5;
    let (x, y, w, h) = (222.0, PLATE.1 + 86.0, 186.0, 30.0);
    let half = w * 0.5;
    let on = usize::from(synced);
    let body = Rect::from_min_size(pos2(x, y), vec2(w, h));
    let paddle = Rect::from_min_size(
        pos2(x + 3.0 + half * on as f32, y + 3.0),
        vec2(half - 6.0, h - 6.0),
    );
    with_brush(ui.painter(), |b| rocker_body(b, m, p, body, paddle, 4.0));
    let tip = frame::tr("delay.tempo.sync_tip");
    for i in 0..2 {
        let r = m.r(x + half * i as f32, y, half, h);
        hits.clock[i] = r;
        let key = ["face.delay.free", "face.delay.sync"][i];
        let word = frame::tr(key);
        let (clicked, st) = press(
            host,
            ui,
            s,
            r,
            ("delay-clock", i),
            "sync",
            word,
            i == on,
            (word, tip),
        );
        with_brush(ui.painter(), |b| {
            let ink = if i == on {
                p.rock_lit
            } else if st.hovered {
                mix(p.rock_dim, p.rock_lit, 0.5)
            } else {
                p.rock_dim
            };
            let t = Words::new(11.5, ink).strong().caps(0.69);
            t.put(
                b,
                s,
                m,
                (x + half * i as f32 + half * 0.5, y + h * 0.5 + 4.0),
                half - 6.0,
                Align2::CENTER_CENTER,
                Src::Key(key),
            );
            if st.focused {
                crate::kit::focus_ring(b, r, m.s(3.0), s);
            }
        });
        if clicked && i != on {
            super::set_sync(host, i == 1, bpm);
        }
    }
}

/// The feel of the note value in three keys: straight, dotted, triplet — the same `note`
/// (base × 3 + feel). With the free clock the key of the feel kept is shown dimmed, and a
/// press turns the song's clock on at the nearest base with that feel.
fn feel(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &DelayInk,
    hits: &mut Hits,
) {
    let spec = host.spec();
    let synced = spec.get("sync") >= 0.5;
    let note = sync::note_index(spec.get("note"));
    let time_ms = spec.get("time_ms");
    let bpm = super::bpm_of(host);
    let (x, y, w, h) = (222.0, PLATE.1 + 160.0, 186.0, 28.0);
    let gap = 5.0;
    let kw = (w - gap * 2.0) / 3.0;
    let k = m.k;
    let tip = frame::tr(if synced {
        "face.delay.feel_tip"
    } else {
        "face.delay.feel_free"
    });
    for i in 0..3 {
        let kx = x + i as f32 * (kw + gap);
        let r = m.r(kx, y, kw, h);
        hits.feel[i] = r;
        let key = [
            "face.delay.feel.0",
            "face.delay.feel.1",
            "face.delay.feel.2",
        ][i];
        let word = frame::tr(key);
        let chosen = note % 3 == i;
        let (clicked, st) = press(
            host,
            ui,
            s,
            r,
            ("delay-feel", i),
            "note",
            word,
            chosen && synced,
            (word, tip),
        );
        with_brush(ui.painter(), |b| {
            let radius = m.s(3.0);
            let (fill, ink, weight) = if chosen && synced {
                (
                    Fill::V(mix(p.acc, p.white, 0.15), p.acc),
                    p.key_on_ink,
                    Weight::SemiBold,
                )
            } else if chosen {
                (
                    Fill::V(mix(p.key, p.acc, 0.35), mix(p.key, p.acc, 0.25)),
                    p.label,
                    Weight::SemiBold,
                )
            } else {
                let lift = if st.hovered { 0.14 } else { 0.08 };
                (
                    Fill::V(mix(p.key, p.white, lift), mix(p.key, p.black, 0.2)),
                    if synced { p.label } else { p.dim },
                    Weight::Medium,
                )
            };
            b.rrect(r, radius, fill);
            b.rrect_stroke(r, radius, 0.8 * k, p.plate_edge);
            let t = Words::new(11.5, ink).weight(weight);
            t.put(
                b,
                s,
                m,
                (kx + kw * 0.5, y + h * 0.5 + 4.0),
                kw - 4.0,
                Align2::CENTER_CENTER,
                Src::Key(key),
            );
            if st.focused {
                crate::kit::focus_ring(b, r, radius, s);
            }
        });
        if clicked {
            if synced {
                if !chosen {
                    host.set("note", (3 * (note / 3) + i) as f32, None);
                }
            } else {
                let n = nearest_base(time_ms, bpm, i);
                host.set_many(&[("sync", 1.0), ("note", n as f32)], "cmd.delay_sync_on");
            }
        }
    }
}

/// The sides on a vertical rocker: ping-pong over both, the paddle at the one chosen, and
/// what it does in one line under it.
fn sides(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &DelayInk,
    hits: &mut Hits,
) {
    let ping = host.spec().get("ping_pong") >= 0.5;
    let (x, y, w, h) = (880.0, PLATE.1 + 80.0, 84.0, 96.0);
    let half = h * 0.5;
    let on = usize::from(!ping);
    let body = Rect::from_min_size(pos2(x, y), vec2(w, h));
    let paddle = Rect::from_min_size(
        pos2(x + 3.0, y + 3.0 + half * on as f32),
        vec2(w - 6.0, half - 6.0),
    );
    with_brush(ui.painter(), |b| rocker_body(b, m, p, body, paddle, 5.0));
    let tip = frame::tr("face.delay.sides_tip");
    for i in 0..2 {
        let r = m.r(x, y + half * i as f32, w, half);
        hits.sides[i] = r;
        let key = ["face.delay.ping_pong", "face.delay.both"][i];
        let word = frame::tr(key);
        let (clicked, st) = press(
            host,
            ui,
            s,
            r,
            ("delay-sides", i),
            "ping_pong",
            word,
            i == on,
            (word, tip),
        );
        with_brush(ui.painter(), |b| {
            let ink = if i == on {
                p.rock_lit
            } else if st.hovered {
                mix(p.rock_dim, p.rock_lit, 0.5)
            } else {
                p.rock_dim
            };
            let t = Words::new(11.0, ink).strong().caps(0.66);
            t.put(
                b,
                s,
                m,
                (x + w * 0.5, y + half * i as f32 + half * 0.5 + 4.0),
                w - 6.0,
                Align2::CENTER_CENTER,
                Src::Key(key),
            );
            if st.focused {
                crate::kit::focus_ring(b, r, m.s(3.0), s);
            }
        });
        if clicked && i != on {
            host.set("ping_pong", if i == 0 { 1.0 } else { 0.0 }, None);
        }
    }
    let line = if ping {
        "face.delay.cross"
    } else {
        "face.delay.alike"
    };
    with_brush(ui.painter(), |b| {
        Words::new(11.0, p.dim).weight(Weight::Medium).put(
            b,
            s,
            m,
            (922.0, PLATE.1 + 204.0),
            130.0,
            Align2::CENTER_CENTER,
            Src::Key(line),
        );
    });
}
