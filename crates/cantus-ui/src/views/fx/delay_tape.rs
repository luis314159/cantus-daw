//! Delay as **a tape echo** (round 51, ADR 0190's way), polished on the approved board
//! `docs/round51/polish/delay-slate.png` (`tools/design/r51polish/delay.py`, build sheet
//! `delay-build.md`). The screen is the delay: the echoes in time over the tape they come from.
//!
//! - **The echoes** (`delay_tape_echoes.rs`): each repeat in three bodies — what is left of
//!   its lows, of 4 kHz and of 8 kHz after its passes through the tone (the unit's own
//!   one-pole, `pass_gain`) — on a scale in dB, the left lane over the right; its stem lit up
//!   to what it carries now.
//! - **The tape** (`delay_tape_ribbon.rs`): the input's level heard lately, running from the
//!   record head at 0; the play head stands at the time, so what sits under it is what the
//!   first repeat plays. What the feedback wrote back is the same history, a time later each.
//! - **The handles** (`delay_tape_handles.rs`): the time and the feedback, on the screen.
//! - **The deck** (`delay_tape_deck.rs`, `delay_tape_keys.rs`, `delay_tape_note.rs`): the note
//!   value as the hero dial, the clock's rocker, the feel on three keys that draw the note and
//!   say its milliseconds, Feedback, Tone, Mix and the sides.
//!
//! The bodies follow from the parameters (the model `delay_view` holds to the real unit); the
//! tape, the lit stems and the meters from the unit's telemetry (`cantus_dsp::delay::tel`),
//! all of one reading: the picture's now is the last block's, never the window's clock. At
//! rest, or bypassed, the tape is bare and nothing moves (ADR 0192).
//!
//! The covering, the plate and the knobs are the unit's in every theme (`skin::boards`'s
//! three rooms); the screen stays a dark phosphor tube, and Night's phosphor blooms.

use super::super::board::{Map, Words};
use super::super::host::FxHost;
use super::{pass_gain, repeats_heard, span_for};
use crate::kit::skin::boards::{DelayPal, DELAY_ROOMS};
use crate::kit::text::Src;
use crate::kit::{with_brush, Brush, Style};
use cantus_dsp::delay::tel;
use cantus_dsp::math;
use egui::{Align2, Rect};

#[path = "delay_tape_deck.rs"]
mod deck;
#[path = "delay_tape_echoes.rs"]
mod echoes;
#[path = "delay_tape_handles.rs"]
mod handles;
#[path = "delay_tape_keys.rs"]
mod keys;
#[path = "delay_tape_lately.rs"]
mod lately;
#[path = "delay_tape_note.rs"]
mod note;
#[path = "delay_tape_ribbon.rs"]
mod ribbon;
#[path = "delay_tape_screen.rs"]
mod screen;

use lately::Lately;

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
    /// The sides' rocker: ping-pong above, both below.
    pub sides: [Rect; 2],
    /// The handles on the screen: the first repeat's time, the feedback on the third
    /// repeat's head (`NOTHING` while that repeat is off the plot), and the play head on the
    /// tape, which drags the time too.
    pub time_handle: Rect,
    pub fb_handle: Rect,
    pub play_head: Rect,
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
            play_head: n,
            glass: n,
        }
    }
}

/// What the tape echo remembers between frames.
#[derive(Debug, Default)]
pub struct Tape {
    pub hits: Hits,
    /// Words with numbers are written here (no allocation once it has grown).
    buf: String,
    /// The input's level heard lately, and that history laid along the time axis.
    lately: Lately,
    /// Each lane's echo at the last block (`tel::ECHO_L`, `tel::ECHO_R`).
    echo: [f32; 2],
    /// The telemetry's block count last frame, and when it last moved: the picture's now.
    blocks: f32,
    moved_at: Option<f64>,
    drag: Option<handles::Drag>,
    gesture: u64,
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

    /// Nothing heard: the tape bare, the meters dark, the stems unlit.
    fn forget(&mut self) {
        self.lately.clear();
        self.echo = [0.0; 2];
        self.moved_at = None;
    }

    /// The telemetry's news at `now` (the window's clock): one reading a block, forgotten a
    /// moment after they stop, or at once when the unit is bypassed. A count that went back is
    /// a unit reset, its line empty: what was heard before is on no tape. Whether a block came
    /// since the last frame.
    fn take(&mut self, tel: &[f32; 64], now: f64, bypassed: bool) -> bool {
        let blocks = tel[tel::BLOCKS];
        if bypassed {
            self.forget();
            self.blocks = blocks;
            return false;
        }
        let fresh = blocks > 0.0 && blocks != self.blocks;
        if fresh {
            if blocks < self.blocks {
                self.lately.clear();
            }
            self.blocks = blocks;
            self.moved_at = Some(now);
            self.echo = [tel[tel::ECHO_L], tel[tel::ECHO_R]];
            self.lately.push(now, tel[tel::IN]);
        } else if self
            .moved_at
            .is_some_and(|t| !(0.0..=STALE_S).contains(&(now - t)))
        {
            self.forget();
        }
        fresh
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

/// The screen's glass on the board (`delay.py`'s `screen`): every other place on it is
/// measured from these.
const GLASS: (f32, f32, f32, f32) = (24.0, 46.0, 952.0, 316.0);
/// The time axis: 0 s and the span's end.
const X0: f32 = 84.0;
const X1: f32 = 930.0;
/// The lanes: 0 dB on the left, the middle line (−60 dB), 0 dB on the right.
const TOP: f32 = 94.0;
const MID: f32 = 175.0;
const BOT: f32 = 256.0;
const LANE: f32 = 81.0;
/// The dB a lane shows, and the level at its middle line: nothing under it is drawn.
const RANGE_DB: f32 = 60.0;
const SILENT: f32 = 0.001;
/// The baseline of the handles' words.
const NAMES: f32 = 87.0;
/// The heads' row, the oxide's top and foot, the strip's rule.
const HEADS: f32 = 261.0;
const OXIDE0: f32 = 278.0;
const OXIDE1: f32 = 312.0;
const STRIP: f32 = 334.0;

/// The time axis: `span` seconds across the plot.
#[derive(Copy, Clone, Debug)]
struct Geo {
    span: f32,
}

impl Geo {
    /// A time (seconds) across the plot (board x).
    fn x(&self, t: f32) -> f32 {
        X0 + (X1 - X0) * (t / self.span)
    }

    /// The time (seconds) at board x.
    fn t(&self, x: f32) -> f32 {
        (x - X0) / (X1 - X0) * self.span
    }

    /// Whether a time stands on the plot.
    fn holds(&self, t: f32) -> bool {
        t <= self.span * (1.0 + 1e-5)
    }
}

/// A level's height in its lane, in points: 0 dB the lane's end, −60 dB the middle line.
fn height(db: f32) -> f32 {
    if db > -RANGE_DB {
        LANE * (1.0 + db / RANGE_DB).min(1.0)
    } else {
        0.0
    }
}

/// The dB whose height is `h` (the inverse of [`height`]).
fn db_at(h: f32) -> f32 {
    ((h / LANE).clamp(0.0, 1.0) - 1.0) * RANGE_DB
}

/// A linear level in dB (nothing: −∞).
fn to_db(level: f32) -> f32 {
    if level > 1e-9 {
        20.0 * math::log10(level)
    } else {
        f32::NEG_INFINITY
    }
}

/// How the repeats fall: what a pass through the feedback takes, in dB, and what the tone
/// takes with it at each of the three bodies' frequencies.
#[derive(Copy, Clone, Debug)]
struct Fall {
    /// The time between repeats, in seconds.
    time: f32,
    feedback: f32,
    /// The feedback in dB (−∞ at 0 %).
    each: f32,
    /// The tone's gain a pass, in dB: the lows (untouched), 4 kHz, 8 kHz.
    tone: [f32; 3],
    ping: bool,
    /// How many repeats are heard down to −60 dB.
    heard: usize,
}

impl Fall {
    fn of(ds: &cantus_dsp::delay::DelaySettings, sr: f32) -> Fall {
        let feedback = ds.feedback.clamp(0.0, 0.98);
        let at = |hz: f32| to_db(pass_gain(ds.tone_hz, sr, hz));
        Fall {
            time: ds.time_ms.max(1.0) / 1000.0,
            feedback,
            each: to_db(feedback),
            tone: [0.0, at(4_000.0), at(super::REF_HZ)],
            ping: ds.ping_pong,
            heard: repeats_heard(feedback),
        }
    }

    /// Repeat `n`'s level (1: the first), in dB, in body `i`.
    fn db(&self, n: usize, i: usize) -> f32 {
        if n <= 1 {
            0.0
        } else {
            (n - 1) as f32 * (self.each + self.tone[i])
        }
    }

    /// When repeat `n` comes, in seconds after the sound.
    fn at(&self, n: usize) -> f32 {
        n as f32 * self.time
    }

    /// How many repeats the plot shows: those heard that fit in the span.
    fn shown(&self, g: &Geo) -> usize {
        let fit = (g.span / self.time * (1.0 + 1e-5)) as usize;
        self.heard.min(fit).min(super::view::MAX_ECHOES)
    }

    /// Whether repeat `n` sounds in the upper lane (left), and in the lower one.
    fn lanes(&self, n: usize) -> [bool; 2] {
        if self.ping {
            [n % 2 == 1, n.is_multiple_of(2)]
        } else {
            [true, true]
        }
    }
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
    let m = Map::of(body);
    let s = s.scaled(m.k);
    let p = DelayPal::pick(&DELAY_ROOMS, &crate::kit::tokens::current());
    let bpm = super::bpm_of(host);
    let ds = super::heard_at(host.spec(), bpm);
    let sr = host.sample_rate().max(1.0);
    let bypassed = host.bypassed() == Some(true);
    let clock = ui.input(|i| i.time);
    let tape = &mut st.tape;
    if !tape.demo.is_empty() {
        let n = tape.demo.len();
        for (i, v) in std::mem::take(&mut tape.demo).into_iter().enumerate() {
            tape.lately.push(clock - (n - i) as f64 / 60.0, v);
        }
        tape.pinned = Some(clock);
    } else if tape.pinned.is_some() && tape.blocks > 0.0 && tel[tel::BLOCKS] != tape.blocks {
        tape.pinned = None;
    }
    let now = tape.pinned.unwrap_or(clock);
    let fresh = tape.take(tel, now, bypassed);
    let g = Geo {
        span: tape.drag.map_or_else(|| span_for(ds.time_ms), |d| d.span),
    };
    let (gx, gy, gw, gh) = GLASS;
    let glass = m.r(gx, gy, gw, gh);
    tape.hits.glass = glass;
    st.display = Some(glass);
    // The handles first, so the picture shows where a drag has got to.
    let hot = handles::interact(host, ui, &m, tape, &g, &ds, bpm);
    let ds = super::heard_at(host.spec(), bpm);
    let fall = Fall::of(&ds, sr);
    tape.lately.lay(tape.moved_at, g.span, &fall);
    with_brush(&ui.painter_at(body), |b| {
        screen::covering(b, body, &p);
        screen::tube(b, &m, &p);
    });
    with_brush(&ui.painter_at(glass), |b| {
        screen::rulers(b, &s, &m, &p, &g, (bpm, transport_bar(host)), &mut tape.buf);
    });
    // The bodies end where they leave the plot: a clip of their own.
    let plot = m.r(X0 - 6.0, TOP - 8.0, X1 - X0 + 6.0, BOT - TOP + 16.0);
    with_brush(&ui.painter_at(plot.intersect(glass)), |b| {
        echoes::bodies(b, &m, &p, &g, &fall);
    });
    with_brush(&ui.painter_at(glass), |b| {
        echoes::stems(b, &m, &p, &g, &fall, &tape.lately);
        ribbon::tape(b, &s, &m, &p, &g, &fall, &tape.lately);
        handles::paint(b, &s, &m, &p, &g, &ds, &fall, hot, &mut tape.buf);
        echoes::meters(b, &s, &m, &p, tape.echo);
        screen::strip(b, &s, &m, &p, &ds, &fall, bpm, &mut tape.buf);
        screen::reflection(b, &m, &p);
    });
    let lit = tape.lately.sounding() || tape.echo.iter().any(|v| *v > SILENT);
    if let (false, true, Some(t), None) = (fresh, lit, tape.moved_at, tape.pinned) {
        // The blocks stopped with sound on the tape (the unit rests, the engine paused): one
        // frame more, to show it bare.
        let left = (t + STALE_S - now).max(0.0) + 0.02;
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_secs_f64(left));
    }
    deck::deck(host, ui, &s, &m, &p, body, &mut tape.hits);
    keys::clock(host, ui, &s, &m, &p, &mut tape.hits, bpm, &mut tape.buf);
    keys::feel(host, ui, &s, &m, &p, &mut tape.hits, bpm, &mut tape.buf);
    keys::sides(host, ui, &s, &m, &p, &mut tape.hits);
    fresh && lit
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

/// Words on the baseline `y` from `x`, as wide as they are; where the next may start.
fn word(b: &mut Brush, s: &Style, m: &Map, words: &Words, (x, y): (f32, f32), src: Src<'_>) -> f32 {
    let w = width(b, s, m, words, src);
    words.put(b, s, m, (x, y), w + 4.0, Align2::LEFT_CENTER, src);
    x + w
}

/// `text` into `buf` with no space a line or a unit may part at: the kit sets a number's unit
/// in another face after its first space, the board's screen keeps one.
fn whole(buf: &mut String, text: &str) {
    buf.extend(text.chars().map(|c| if c == ' ' { '\u{a0}' } else { c }));
}

/// A time in milliseconds as the board writes it: «31.2 ms», «375 ms», «1.50 s», «12.0 s».
fn write_time(buf: &mut String, ms: f32) {
    use std::fmt::Write as _;
    let _ = if ms < 99.95 {
        write!(buf, "{ms:.1}\u{a0}ms")
    } else if ms < 999.5 {
        write!(buf, "{ms:.0}\u{a0}ms")
    } else if ms < 9_995.0 {
        write!(buf, "{:.2}\u{a0}s", ms / 1000.0)
    } else {
        write!(buf, "{:.1}\u{a0}s", ms / 1000.0)
    };
}

/// `v` dB with a true minus, no sign on a zero, «−∞» for nothing.
fn write_db(buf: &mut String, v: f32) {
    use std::fmt::Write as _;
    if v == f32::NEG_INFINITY {
        buf.push_str("\u{2212}\u{221e}");
        return;
    }
    let sign = if v <= -0.05 { "\u{2212}" } else { "" };
    let _ = write!(buf, "{sign}{:.1}", v.abs());
}
