//! Vibrans as **a pitch ribbon** (round 51, ADR 0190's way; the approved board
//! `docs/round51/faces/vibrans-A-aprobada.png`, polished in `vibrans-pulido.jpg`): one
//! picture of a held note — the wobble, its rise and its depth in one ribbon on a backlit
//! LCD — and under it, in the same glass, the controls that draw it: Rise under the rise,
//! Rate under one cycle, Depth under the depth arrow.
//!
//! The ribbon is drawn from the settings (what the vibrato *will* do to a note held from
//! its start), with the playhead where the unit is now; the note heard now is named at the
//! top right, live from the unit's telemetry («—» when none is heard). Nothing moves at
//! rest: the playhead follows the telemetry, which stops with the audio (ADR 0192).

use super::super::board::{self as bd, Map, Readout, Words};
use super::super::host::FxHost;
use super::super::{controls, frame, modfx};
use super::pitch_at;
use crate::kit::board::{self as part, RingInk};
use crate::kit::cell::CellLook;
use crate::kit::color::with_alpha;
use crate::kit::hint::{self, Caps};
use crate::kit::skin::boards::{VibransInk, VibransPal, VIBRANS_ROOMS};
use crate::kit::text::Src;
use crate::kit::{with_brush, Brush, Fill, State, Style};
use cantus_dsp::modfx_clock::tel;
use cantus_dsp::modfx_lfo::{Rate, Shape};
use cantus_dsp::vibrans::{VibransSettings, T_PITCH, T_RISE};
use egui::{pos2, vec2, Align2, Pos2, Rect, Sense};
use std::fmt::Write as _;

/// Where each control was drawn last frame (tests point at them).
#[derive(Copy, Clone, Debug)]
pub struct Hits {
    /// Free, Sync.
    pub clock: [Rect; 2],
    /// Sine, triangle.
    pub shapes: [Rect; 2],
    pub spread: Rect,
    pub rise: Rect,
    pub rate: Rect,
    pub depth: Rect,
    pub mix: Rect,
    pub out: Rect,
    /// The rise/depth handle on the ribbon.
    pub handle: Rect,
    /// The ribbon's LCD, and the note's readout.
    pub ribbon: Rect,
    pub note: Rect,
}

impl Default for Hits {
    fn default() -> Self {
        let n = Rect::NOTHING;
        Hits {
            clock: [n; 2],
            shapes: [n; 2],
            spread: n,
            rise: n,
            rate: n,
            depth: n,
            mix: n,
            out: n,
            handle: n,
            ribbon: n,
            note: n,
        }
    }
}

/// What the ribbon remembers between frames.
#[derive(Debug, Default)]
pub struct Ribbon {
    pub hits: Hits,
    /// Words with numbers are written here (no allocation once it has grown).
    buf: String,
}

/// The LCD on the board, the plot's left and right ends and its centre line.
const LCD: (f32, f32, f32, f32) = (24.0, 78.0, 952.0, 286.0);
const PX0: f32 = 84.0;
const PX1: f32 = 960.0;
const CY: f32 = 218.0;
/// The note starts this far in, seconds.
const ON: f32 = 0.12;
/// The lower glass.
const GLASS: (f32, f32, f32, f32) = (24.0, 372.0, 952.0, 228.0);
/// The vibrato's three controls, each under its part of the ribbon.
const RISE_X: f32 = 330.0;
const RATE_X: f32 = 486.0;
const DEPTH_X: f32 = 680.0;
/// A hero dial's cell (Rate, Depth) and a small ring's (Rise, Stereo, Mix, Output).
const HERO_W: f32 = 150.0;
const HERO_H: f32 = 196.0;
const HERO_R: f32 = 50.0;
const SMALL_W: f32 = 92.0;
const SMALL_H: f32 = 134.0;
/// A small ring's top on the board, its radius and its centre below the top.
const SMALL_Y: f32 = WELLS_Y - 10.0 - 114.0;
const SMALL_R: f32 = 28.0;
const SMALL_C: f32 = 58.0;
/// Points the ribbon is drawn with.
const N: usize = 360;
/// How far (board points) the measured cycle's first tick keeps from the rise's handle.
const CLEAR: f32 = 56.0;
/// Where every value in the lower glass is read: the wells' common centre line (polish —
/// the small rings' readouts on the heroes' line, so no pocket of glass is left empty
/// under them or under the motion column).
const WELLS_Y: f32 = 576.0;

/// Everything the ribbon draws and reaches, in `body`.
#[allow(clippy::too_many_arguments)]
pub(super) fn body_ui(
    host: &mut dyn FxHost,
    st: &mut super::State,
    ui: &mut egui::Ui,
    s: &Style,
    body: Rect,
    tel: &[f32; 64],
    vs: &VibransSettings,
) {
    let m = Map::window(body);
    // The unit's accent, never the theme's modulation hue (round 32), at the board's scale.
    let s = modfx::body(s).scaled(m.k);
    let p = VibransPal::pick(&VIBRANS_ROOMS, &crate::kit::tokens::current());
    let (x, y, w, h) = LCD;
    let lcd = m.r(x, y, w, h);
    st.ribbon.hits.ribbon = lcd;
    st.display = Some(lcd);
    let hz = rate_hz(vs, tel);
    let rb = &mut st.ribbon;
    let geo = Geo::of(vs, hz);
    with_brush(&ui.painter_at(body), |b| {
        b.rect(b.snap_rect(body), Fill::Solid(p.deck));
        card(b, &s, &m, &p, tel, &mut rb.buf, &mut rb.hits);
        ribbon(b, &s, &m, &p, vs, tel, &geo, &mut rb.buf);
        glass(b, &s, &m, &p);
    });
    handle(host, ui, &s, &m, &p, vs, &geo, &mut rb.hits);
    motion(host, ui, &s, &m, &p, &mut rb.hits);
    vibrato(host, ui, &s, &m, &p, &mut rb.hits);
    output(host, ui, &s, &m, &p, &mut rb.hits);
    if ui.rect_contains_pointer(rb.hits.note) {
        hint::set_text(
            ui.ctx(),
            frame::tr("face.vibrans.note"),
            frame::tr("face.vibrans.note_tip"),
            Caps::NONE,
        );
    }
}

/// The LFO's rate now, Hz: the knob's, or the note value's at the song's tempo.
fn rate_hz(vs: &VibransSettings, tel: &[f32; 64]) -> f32 {
    match vs.lfo.rate {
        Rate::Hz(h) => h as f32,
        Rate::Beats(beats) => {
            let tempo = if tel[tel::TEMPO] > 0.0 {
                tel[tel::TEMPO]
            } else {
                120.0
            };
            tempo / (60.0 * (beats as f32).max(1e-3))
        }
    }
}

/// The ribbon's geometry for these settings: its time span, cents per point and where its
/// marks go (seconds from the left end).
#[derive(Copy, Clone, Debug)]
struct Geo {
    /// Seconds across.
    span: f32,
    /// Points per cent, and the cents at the plot's edge.
    k: f32,
    cents: f32,
    hz: f32,
    rise: f32,
    depth: f32,
    /// One cycle measured after the rise: its start and end.
    t1: f32,
    t2: f32,
}

impl Geo {
    fn of(vs: &VibransSettings, hz: f32) -> Geo {
        let hz = hz.max(0.05);
        let rise = vs.rise_ms.max(0.0) * 0.001;
        let span = (ON + rise + 3.0 / hz).clamp(1.4, 4.0);
        let cents = if vs.depth_cents > 45.0 { 100.0 } else { 50.0 };
        let k = 115.0 / cents;
        // One whole cycle after the rise, a quarter in (from a crest to the next), its
        // first tick clear of the rise's handle by [`CLEAR`] at least (polish: a cycle that
        // began just after the rise ended put its bracket on the handle).
        let px = (PX1 - PX0) / span;
        let mut c1 = (rise * hz).ceil();
        let mut t1 = ON + (c1 + 0.25) / hz;
        while (t1 - ON - rise) * px < CLEAR && t1 + 2.0 / hz <= span - 0.02 {
            c1 += 1.0;
            t1 = ON + (c1 + 0.25) / hz;
        }
        if t1 + 1.0 / hz > span - 0.02 {
            t1 = (span - 0.02 - 1.0 / hz).max(ON);
        }
        Geo {
            span,
            k,
            cents,
            hz,
            rise,
            depth: vs.depth_cents.max(0.0),
            t1,
            t2: t1 + 1.0 / hz,
        }
    }

    /// The board's x of `t` seconds.
    fn x(&self, t: f32) -> f32 {
        PX0 + (PX1 - PX0) * (t / self.span).clamp(0.0, 1.0)
    }

    /// The depth's share at `t`: nothing before the note, then the rise.
    fn env(&self, t: f32) -> f32 {
        if t < ON {
            0.0
        } else if self.rise <= 0.0 {
            1.0
        } else {
            ((t - ON) / self.rise).min(1.0)
        }
    }
}

/// The instrument's one card: its title, the two channels' keys and the note heard now.
fn card(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &VibransInk,
    tel: &[f32; 64],
    buf: &mut String,
    hits: &mut Hits,
) {
    let k = m.k;
    let r = m.r(14.0, 46.0, 972.0, 562.0);
    let radius = 6.0 * k;
    b.rrect(
        r.translate(vec2(0.0, 1.5 * k)),
        radius,
        Fill::Solid(with_alpha(p.black, p.shade)),
    );
    b.rrect(
        r,
        radius,
        Fill::V(
            crate::kit::color::mix(p.card, p.white, 0.04),
            crate::kit::color::mix(p.card, p.black, 0.08),
        ),
    );
    b.rrect_stroke(r, radius, k, p.edge);
    b.rrect(m.r(24.0, 57.0, 3.0, 10.0), 1.2 * k, Fill::Solid(p.acc));
    Words::label(10.5, p.label).caps(1.47).put(
        b,
        s,
        m,
        (33.0, 66.0),
        420.0,
        Align2::LEFT_CENTER,
        Src::Key("face.vibrans.title"),
    );
    // The channels' keys: a dot of each trace's colour and its word.
    let mut x = 702.0;
    for (ink, key) in [
        (p.wave, "face.vibrans.left"),
        (p.wave2, "face.vibrans.right"),
    ] {
        b.circle(m.p(x, 62.0), 3.4 * k, Fill::Solid(ink));
        let used = Words::new(10.5, p.label).put(
            b,
            s,
            m,
            (x + 8.0, 66.0),
            70.0,
            Align2::LEFT_CENTER,
            Src::Key(key),
        );
        x = (used.right() - m.p(0.0, 0.0).x) / k + 14.0;
    }
    // The note heard now, live; «—» when none is.
    let well = m.r(822.0, 52.0, 154.0, 20.0);
    hits.note = well;
    part::well(b, well, 4.0 * k, p.well, p.well_edge, p.white, k);
    let hz = tel[T_PITCH];
    buf.clear();
    if hz > 0.0 && tel[tel::BLOCKS] > 0.0 {
        let (name, oct) = note_of(hz);
        let _ = write!(buf, "{name}{oct}");
        let left = Rect::from_min_max(well.min, pos2(well.left() + 44.0 * k, well.bottom()));
        Words::new(11.5, p.ink)
            .mono()
            .put_in(b, s, m.tk, left, egui::Align::Center, Src::Str(buf));
        buf.clear();
        let _ = write!(buf, "{hz:.1} Hz");
        let right = Rect::from_min_max(pos2(well.left() + 44.0 * k, well.top()), well.max)
            .shrink2(vec2(8.0 * k, 0.0));
        Words::new(10.5, p.dim)
            .mono()
            .put_in(b, s, m.tk, right, egui::Align::Max, Src::Str(buf));
    } else {
        Words::new(11.5, p.dim).mono().put_in(
            b,
            s,
            m.tk,
            well,
            egui::Align::Center,
            Src::Str("\u{2014}"),
        );
    }
}

/// The note nearest `hz` (A4 = 440 Hz) and its octave.
pub fn note_of(hz: f32) -> (&'static str, i32) {
    const NAMES: [&str; 12] = [
        "C",
        "C\u{266f}",
        "D",
        "D\u{266f}",
        "E",
        "F",
        "F\u{266f}",
        "G",
        "G\u{266f}",
        "A",
        "A\u{266f}",
        "B",
    ];
    let midi = (69.0 + 12.0 * cantus_dsp::math::log2(hz / 440.0)).round() as i32;
    (NAMES[midi.rem_euclid(12) as usize], midi.div_euclid(12) - 1)
}

/// The backlit LCD and the ribbon of a held note: the cents grid, the time under it, the
/// depth's envelope, the two channels' pitch, the note-on line, the rise's bracket, one
/// cycle measured, the depth's arrow and the playhead.
#[allow(clippy::too_many_arguments)]
fn ribbon(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &VibransInk,
    vs: &VibransSettings,
    tel: &[f32; 64],
    g: &Geo,
    buf: &mut String,
) {
    let k = m.k;
    let (lx, ly, lw, lh) = LCD;
    let lcd = m.r(lx, ly, lw, lh);
    b.rrect(lcd.expand(k), 5.0 * k, Fill::Solid(p.lcd_edge));
    b.rrect(lcd, 4.0 * k, Fill::V(p.lcd_top, p.lcd_bot));
    if p.sheen > 0.0 {
        let top = Rect::from_min_size(lcd.min, vec2(lcd.width(), lcd.height() * 0.42));
        b.rrect(
            top,
            4.0 * k,
            Fill::V(with_alpha(p.white, p.sheen), with_alpha(p.white, 0.0)),
        );
    }
    let axis = Words::new(10.0, p.l_ax).mono();
    // The cents: a line each quarter of the scale, the centre brighter.
    for i in [-2.0f32, -1.0, 1.0, 2.0] {
        let c = g.cents * 0.5 * i;
        let y = CY - c * g.k;
        b.hline(m.p(PX0, 0.0).x, m.p(PX1, 0.0).x, m.p(0.0, y).y, k, p.grid);
        buf.clear();
        let _ = write!(buf, "{c:+.0}");
        axis.put(
            b,
            s,
            m,
            (PX0 - 8.0, y + 3.5),
            40.0,
            Align2::RIGHT_CENTER,
            Src::Str(buf),
        );
    }
    b.hline(
        m.p(PX0, 0.0).x,
        m.p(PX1, 0.0).x,
        m.p(0.0, CY).y,
        1.2 * k,
        p.grid_hi,
    );
    Words::new(9.5, p.l_ax).put(
        b,
        s,
        m,
        (PX0 - 8.0, ly + 16.0),
        60.0,
        Align2::RIGHT_CENTER,
        Src::Key("face.vibrans.cents"),
    );
    // The time: a tick every quarter, half or whole second.
    let step = if g.span <= 1.5 {
        0.25
    } else if g.span <= 3.0 {
        0.5
    } else {
        1.0
    };
    let mut t = 0.0f32;
    while t <= g.span + 1e-3 {
        let x = g.x(t);
        b.vline(
            m.p(x, 0.0).x,
            m.p(0.0, ly + 8.0).y,
            m.p(0.0, ly + lh - 24.0).y,
            k,
            with_alpha(p.grid, 0.7),
        );
        buf.clear();
        if t == 0.0 {
            buf.push('0');
        } else {
            let _ = write!(buf, "{t:.2} s");
        }
        axis.put(
            b,
            s,
            m,
            (x, ly + lh - 9.0),
            60.0,
            Align2::CENTER_CENTER,
            Src::Str(buf),
        );
        t += step;
    }
    // The depth's envelope and the two channels' pitch.
    let mut top = [Pos2::ZERO; N + 1];
    let mut bot = [Pos2::ZERO; N + 1];
    let mut left = [Pos2::ZERO; N + 1];
    let mut right = [Pos2::ZERO; N + 1];
    for i in 0..=N {
        let t = g.span * i as f32 / N as f32;
        let e = g.env(t) * g.depth;
        let x = g.x(t);
        top[i] = m.p(x, CY - e * g.k);
        bot[i] = m.p(x, CY + e * g.k);
        let (pl, pr) = if t < ON {
            (0.0, 0.0)
        } else {
            pitch_at(vs, f64::from((t - ON) * g.hz))
        };
        left[i] = m.p(x, CY - pl * e * g.k);
        right[i] = m.p(x, CY - pr * e * g.k);
    }
    if g.depth > 0.0 {
        b.between(&top, &bot, with_alpha(p.wave, 0.10));
        b.polyline(&top, k, with_alpha(p.wave, 0.55));
        b.polyline(&bot, k, with_alpha(p.wave, 0.55));
    }
    if vs.spread > 0.0 {
        b.polyline(&right, 1.4 * k, p.wave2);
    }
    b.polyline(&left, 2.2 * k, p.wave);
    // The note's start.
    let xo = m.p(g.x(ON), 0.0).x;
    b.dashed(
        &[
            pos2(xo, m.p(0.0, ly + 26.0).y),
            pos2(xo, m.p(0.0, ly + lh - 24.0).y),
        ],
        k,
        with_alpha(p.l_hi, 0.7),
        3.0 * k,
        3.0 * k,
    );
    Words::label(9.5, p.l_hi).caps(0.76).put(
        b,
        s,
        m,
        (g.x(ON) + 5.0, ly + 22.0),
        120.0,
        Align2::LEFT_CENTER,
        Src::Key("face.vibrans.note_on"),
    );
    // The playhead first: the measures' chips sit on it, so it never crosses their words
    // (ADR 0175 rule 1).
    playhead(b, m, p, vs, tel, g);
    if g.depth > 0.0 {
        marks(b, s, m, p, vs, g, buf);
    }
}

/// A chip on the LCD: an opaque backing (the traces pass behind it), its engraved word and
/// its value; `x` is its left end. Its width follows the words.
#[allow(clippy::too_many_arguments)]
fn chip(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &VibransInk,
    (x, y): (f32, f32),
    key: &'static str,
    value: &str,
) -> Rect {
    let k = m.k;
    let word_w = frame::tr(key).chars().count() as f32 * 7.4 + 8.0;
    let value_w = value.chars().count() as f32 * 6.6 + 6.0;
    let w = 6.0 + word_w + value_w + 6.0;
    let r = m.r(x, y - 9.0, w, 18.0);
    b.rrect(r, 3.0 * k, Fill::Solid(p.chip));
    b.rrect_stroke(r, 3.0 * k, 0.8 * k, with_alpha(p.l_ax, 0.35));
    Words::label(9.5, p.l_ax).caps(0.76).put(
        b,
        s,
        m,
        (x + 6.0, y + 4.0),
        word_w,
        Align2::LEFT_CENTER,
        Src::Key(key),
    );
    Words::new(10.5, p.l_ink).mono().put(
        b,
        s,
        m,
        (x + w - 6.0, y + 4.0),
        value_w,
        Align2::RIGHT_CENTER,
        Src::Str(value),
    );
    r
}

/// The ribbon's measures: the rise's bracket under the envelope, one cycle measured over
/// it, the depth's arrow and their chips.
fn marks(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &VibransInk,
    vs: &VibransSettings,
    g: &Geo,
    buf: &mut String,
) {
    let k = m.k;
    let reach = g.depth * g.k;
    // The rise: from the note's start to the full depth.
    if g.rise > 0.0 {
        let (x0, x1) = (g.x(ON), g.x(ON + g.rise));
        let by = (CY + reach + 26.0).min(LCD.1 + LCD.3 - 30.0);
        let ink = p.wave;
        b.segment(m.p(x0, by), m.p(x1, by), 1.4 * k, ink, false);
        for x in [x0, x1] {
            b.segment(m.p(x, by - 4.0), m.p(x, by + 4.0), 1.4 * k, ink, false);
        }
        buf.clear();
        controls::write_readout(vs.rise_ms, "ms", buf);
        chip(b, s, m, p, (x0 + 18.0, by - 14.0), "face.vibrans.rise", buf);
    }
    // One cycle, a crest to the next, and its length and rate.
    let (x1, x2) = (g.x(g.t1), g.x(g.t2));
    let yb = CY - reach - 12.0;
    let ink = with_alpha(p.l_ink, 0.85);
    b.segment(m.p(x1, yb), m.p(x2, yb), 1.1 * k, ink, false);
    for x in [x1, x2] {
        b.segment(m.p(x, yb - 4.0), m.p(x, yb + 4.0), 1.1 * k, ink, false);
    }
    buf.clear();
    let ms = 1000.0 / g.hz;
    match vs.lfo.rate {
        Rate::Beats(_) => {
            let i = host_div(vs);
            let _ = write!(buf, "{} \u{b7} {ms:.0} ms", modfx::DIV_NAMES[i]);
        }
        Rate::Hz(_) => {
            let _ = write!(buf, "{ms:.0} ms \u{b7} {:.2} Hz", g.hz);
        }
    }
    // An opaque backing under the words: the envelope's edge may pass there.
    let wide = buf.chars().count() as f32 * 6.4 + 12.0;
    let lab = Rect::from_center_size(m.p((x1 + x2) * 0.5, yb - 10.0), vec2(wide, 16.0) * k);
    b.rrect(lab, 3.0 * k, Fill::Solid(p.chip));
    Words::new(10.0, p.l_ink)
        .mono()
        .put_in(b, s, m.tk, lab, egui::Align::Center, Src::Str(buf));
    // The depth: an arrow either way at the depth's control, its chip beside it.
    let dx = DEPTH_X;
    let (yt, yb) = (CY - reach, CY + reach);
    let a = with_alpha(p.l_ink, 0.9);
    b.segment(m.p(dx, yt), m.p(dx, yb), 1.2 * k, a, false);
    for (y, d) in [(yt, 6.0), (yb, -6.0)] {
        b.polyline(
            &[m.p(dx - 4.0, y + d), m.p(dx, y), m.p(dx + 4.0, y + d)],
            1.2 * k,
            a,
        );
    }
    buf.clear();
    let _ = write!(buf, "\u{b1}{:.0} ct", g.depth);
    chip(b, s, m, p, (dx + 8.0, CY), "face.vibrans.depth", buf);
}

/// The note value a synced vibrato runs at (an index into `DIV_NAMES`).
fn host_div(vs: &VibransSettings) -> usize {
    let Rate::Beats(beats) = vs.lfo.rate else {
        return 0;
    };
    (0..modfx::DIV_NAMES.len())
        .min_by(|&a, &b| {
            let da = (cantus_dsp::modfx_clock::division_beats(a as f32) - beats).abs();
            let db = (cantus_dsp::modfx_clock::division_beats(b as f32) - beats).abs();
            da.total_cmp(&db)
        })
        .unwrap_or(0)
}

/// Where the unit is now: on the rise while it rises, then in the measured cycle at the
/// LFO's phase; hidden when no sound is passing (and still with the telemetry at rest).
fn playhead(
    b: &mut Brush,
    m: &Map,
    p: &VibransInk,
    vs: &VibransSettings,
    tel: &[f32; 64],
    g: &Geo,
) {
    if tel[tel::BLOCKS] <= 0.0 || tel[tel::IN_PEAK] <= -120.0 {
        return;
    }
    let k = m.k;
    let rising = g.rise > 0.0 && tel[T_RISE] < 1.0;
    let t = if rising {
        ON + tel[T_RISE].clamp(0.0, 1.0) * g.rise
    } else {
        let whole = ((g.t1 - ON) * g.hz).floor();
        let mut c = whole + tel[tel::PHASE_L].clamp(0.0, 1.0);
        if ON + c / g.hz < g.t1 {
            c += 1.0;
        }
        ON + c / g.hz
    };
    let x = g.x(t);
    let (_, ly, _, lh) = LCD;
    b.vline(
        m.p(x, 0.0).x,
        m.p(0.0, ly + 8.0).y,
        m.p(0.0, ly + lh - 24.0).y,
        k,
        with_alpha(p.play, 0.55),
    );
    let (pl, _) = pitch_at(vs, f64::from((t - ON).max(0.0) * g.hz));
    let y = CY - pl * g.env(t) * g.depth * g.k;
    b.circle(m.p(x, y), 3.6 * k, Fill::Solid(p.play));
}

/// The lower glass: the same instrument, a darker pane, the three sections' engraved
/// names, and on its top edge a notch over each of the vibrato's controls — Rise, Rate and
/// Depth — marking where it sits under the picture, as the approved board has them: each
/// a small inlay of the accent framed in the glass's own edge, cut into the edge (no mark
/// floating in the gap).
fn glass(b: &mut Brush, s: &Style, m: &Map, p: &VibransInk) {
    let k = m.k;
    let (x, y, w, h) = GLASS;
    let r = m.r(x, y, w, h);
    b.rrect(r, 4.0 * k, Fill::V(p.gl_top, p.gl_bot));
    b.rrect_stroke(r, 4.0 * k, k, p.lcd_edge);
    b.hline(
        r.left() + 4.0 * k,
        r.right() - 4.0 * k,
        r.top() + k,
        0.8 * k,
        with_alpha(p.white, if p.light { 0.6 } else { 0.08 }),
    );
    for x in [RISE_X, RATE_X, DEPTH_X] {
        let cx = m.p(x, 0.0).x;
        part::notch(b, cx, r.top() - 0.5 * k, 7.0 * k, p.lcd_edge);
        part::notch(b, cx, r.top() + 0.6 * k, 4.4 * k, p.acc);
    }
    header(b, s, m, p, (36.0, 236.0), "face.vibrans.motion", false);
    header(b, s, m, p, (262.0, 776.0), "face.vibrans.vibrato", true);
    header(b, s, m, p, (800.0, 964.0), "face.vibrans.output", false);
}

/// An engraved section name with its printed rule (`Plate::Engraved`), from its start or
/// centred with a rule either side.
fn header(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &VibransInk,
    (x0, x1): (f32, f32),
    key: &'static str,
    centred: bool,
) {
    let k = m.k;
    let y = 396.0;
    let t = Words::label(10.5, p.label).caps(1.9);
    let (at, align) = if centred {
        ((x0 + x1) * 0.5, Align2::CENTER_CENTER)
    } else {
        (x0, Align2::LEFT_CENTER)
    };
    let used = t.put(b, s, m, (at, y), x1 - x0, align, Src::Key(key));
    let rule_y = m.p(0.0, y - 4.0).y;
    let (l, r) = (m.p(x0, 0.0).x, m.p(x1, 0.0).x);
    if centred {
        b.hline(l, used.left() - 10.0 * k, rule_y, k, p.rule);
    }
    b.hline(used.right() + 10.0 * k, r, rule_y, k, p.rule);
}

/// The handle at the rise's end and the depth's top: across sets the rise, up and down the
/// depth, both in one step of undo.
#[allow(clippy::too_many_arguments)]
fn handle(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &VibransInk,
    vs: &VibransSettings,
    g: &Geo,
    hits: &mut Hits,
) {
    let k = m.k;
    let at = m.p(g.x(ON + g.rise), CY - g.depth * g.k);
    let r = Rect::from_center_size(at, vec2(20.0, 20.0) * k);
    hits.handle = r;
    let resp = ui.interact(r, ui.id().with("vibrans-handle"), Sense::click_and_drag());
    if resp.dragged() {
        let d = resp.drag_delta() / k;
        if d.x != 0.0 {
            let ms = g.span * 1000.0 / (PX1 - PX0);
            let rise = (vs.rise_ms + d.x * ms).clamp(0.0, 2000.0);
            host.set("rise", rise.round(), Some("handle"));
        }
        if d.y != 0.0 {
            let depth = (vs.depth_cents - d.y / g.k).clamp(0.0, 100.0);
            host.set("depth", depth.round(), Some("handle"));
        }
    }
    if resp.drag_stopped() {
        host.end_gesture();
    }
    let st = State::of(&resp, false);
    with_brush(ui.painter(), |b| {
        b.circle(at, 7.0 * k, Fill::Solid(with_alpha(p.wave, 0.25)));
        if st.hovered || st.active {
            b.circle_stroke(at, 9.0 * k, k, with_alpha(p.wave, 0.8));
        }
        b.circle(at, 4.5 * k, Fill::Solid(p.white));
        b.circle_stroke(at, 4.5 * k, 2.0 * k, p.wave);
        if st.focused {
            crate::kit::focus_ring(b, r, 10.0 * k, s);
        }
    });
    if resp.hovered() || resp.dragged() {
        hint::set_text(
            ui.ctx(),
            frame::tr("face.vibrans.handle"),
            frame::tr("face.vibrans.handle_tip"),
            Caps::NONE,
        );
    }
}

/// A row of keys for a stepped parameter, drawn as the board draws them: a sunk trough,
/// the chosen key lit in the accent. `glyph` draws a key's face (a word or a shape).
#[allow(clippy::too_many_arguments)]
fn keys(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &VibransInk,
    key: &'static str,
    rects: &[Rect],
    words: &[&'static str],
    tip: &'static str,
    glyph: &dyn Fn(&mut Brush, Rect, usize, egui::Color32),
) {
    let k = m.k;
    let now = host.spec().get(key).round().max(0.0) as usize;
    let name = host
        .spec()
        .kind
        .param(key)
        .map_or("", |q| frame::tr(q.label_key));
    for (i, &r) in rects.iter().enumerate() {
        let on = i == now;
        let resp = ui.interact(r, ui.id().with(("vibrans-keys", key, i)), Sense::click());
        let word = frame::tr(words[i]);
        resp.widget_info(|| {
            egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, on, word)
        });
        let st = State::of(&resp, false).lit(on);
        with_brush(ui.painter(), |b| {
            let radius = 4.0 * k;
            if on {
                b.rrect(
                    r,
                    radius,
                    Fill::V(p.acc, crate::kit::color::mix(p.acc, p.black, 0.15)),
                );
            } else {
                let top = crate::kit::color::mix(p.btn, p.white, 0.08);
                b.rrect(
                    r,
                    radius,
                    Fill::V(top, crate::kit::color::mix(p.btn, p.black, 0.2)),
                );
                let edge = if st.hovered { p.label } else { p.well_edge };
                b.rrect_stroke(r, radius, 0.8 * k, edge);
            }
            let ink = if on { p.btn_on_ink } else { p.label };
            glyph(b, r, i, ink);
            if st.focused {
                crate::kit::focus_ring(b, r, radius, s);
            }
        });
        let learnt = controls::stepped_offer(ui, s, host, key, name, &resp);
        if resp.clicked() && !on && !learnt {
            host.set(key, i as f32, None);
        }
        if resp.hovered() {
            hint::set_text(ui.ctx(), word, frame::tr(tip), Caps::NONE);
        }
    }
}

/// Motion: the clock (free or with the song), the shape, the stereo phase.
fn motion(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &VibransInk,
    hits: &mut Hits,
) {
    with_brush(ui.painter(), |b| {
        let lab = Words::label(10.0, p.label).caps(1.2);
        for (y, key) in [(420.0, "face.vibrans.clock"), (474.0, "face.vibrans.shape")] {
            lab.put(
                b,
                s,
                m,
                (36.0, y),
                200.0,
                Align2::LEFT_CENTER,
                Src::Key(key),
            );
        }
    });
    hits.clock = [
        m.r(36.0, 428.0, 100.0, 26.0),
        m.r(136.0, 428.0, 100.0, 26.0),
    ];
    let tk = m.tk;
    let word_glyph = |b: &mut Brush, r: Rect, i: usize, ink: egui::Color32| {
        let key = ["face.vibrans.free", "face.vibrans.sync"][i];
        Words::new(10.5, ink)
            .strong()
            .put_in(b, s, tk, r, egui::Align::Center, Src::Key(key));
    };
    keys(
        host,
        ui,
        s,
        m,
        p,
        "sync",
        &hits.clock,
        &["face.vibrans.free", "face.vibrans.sync"],
        "face.vibrans.clock_tip",
        &word_glyph,
    );
    hits.shapes = [m.r(36.0, 482.0, 98.0, 30.0), m.r(138.0, 482.0, 98.0, 30.0)];
    let k = m.k;
    let shape_glyph = |b: &mut Brush, r: Rect, i: usize, ink: egui::Color32| {
        let g = r.shrink2(vec2(30.0, 8.0) * k);
        modfx::shape_glyph(b, g, [Shape::Sine, Shape::Triangle][i], ink, k * 1.1);
    };
    keys(
        host,
        ui,
        s,
        m,
        p,
        "shape",
        &hits.shapes,
        &["modfx.shape.0", "modfx.shape.1"],
        "modfx.shape_tip",
        &shape_glyph,
    );
    // Stereo: a small ring with its name and readout beside it (the column's foot).
    let r = m.r(36.0, WELLS_Y - 40.0, 200.0, 56.0);
    hits.spread = r;
    let paint = |b: &mut Brush, rect: Rect, s: &Style, st: State, l: &CellLook<'_>| {
        let Some(kl) = bd::look(l) else {
            return;
        };
        let kk = rect.width() / 200.0;
        let c = pos2(rect.left() + 26.0 * kk, rect.center().y);
        let r = 22.0 * kk;
        part::ring(
            b,
            c,
            r,
            kl.value,
            0.0,
            3.4 * kk,
            &ring_ink(p, st.disabled),
            kk,
        );
        hover(b, c, r, st, p, kk);
        let words = Rect::from_min_size(
            pos2(rect.left() + 60.0 * kk, rect.top() + 4.0 * kk),
            vec2(130.0, 20.0) * kk,
        );
        Words::label(10.5, p.label).caps(1.26).put_in(
            b,
            s,
            m.tk,
            words,
            egui::Align::Min,
            Src::Key("face.vibrans.stereo"),
        );
        let well = spread_value(rect, s);
        part::well(b, well, 4.0 * kk, p.well, p.well_edge, p.white, kk);
        bd::readout(
            b,
            s,
            m,
            well,
            well.left() + 36.0 * kk,
            l.value,
            &small_ink(p, false),
        );
        bd::marks(b, c, r + 4.0 * kk, s, st, l);
    };
    bd::knob(
        ui,
        s,
        host,
        "spread",
        &modfx::deg_pill,
        r,
        spread_value,
        &paint,
    );
}

/// Stereo's well, beside its ring.
fn spread_value(rect: Rect, _s: &Style) -> Rect {
    let kk = rect.width() / 200.0;
    Rect::from_min_size(
        pos2(rect.left() + 60.0 * kk, rect.top() + 30.0 * kk),
        vec2(66.0, 20.0) * kk,
    )
}

/// A ring's inks: the accent's arc, or a dim one when the ring is not used now.
fn ring_ink(p: &VibransInk, dim: bool) -> RingInk {
    RingInk {
        track: p.track,
        arc: if dim { p.dim } else { p.acc },
        body: p.body,
        dot: p.white,
        shade: p.black,
        light: p.white,
    }
}

/// A small readout's inks.
fn small_ink(p: &VibransInk, dim: bool) -> Readout {
    Readout {
        value: if dim { p.dim } else { p.ink },
        unit: p.dim,
        size: 11.5,
        unit_size: 9.5,
    }
}

/// The accent's ring round a knob under the hand.
fn hover(b: &mut Brush, c: Pos2, r: f32, st: State, p: &VibransInk, kk: f32) {
    if (st.hovered || st.active) && !st.disabled {
        b.circle_stroke(c, r + 4.0 * kk, kk, with_alpha(p.acc, 0.55));
    }
}

/// The marks that tie a control to its part of the ribbon: the rise's ramp, a cycle
/// between two ticks, the depth's double arrow (drawn as strokes, `kk` the cell's scale).
fn glyph(b: &mut Brush, kind: usize, at: Pos2, ink: egui::Color32, kk: f32) {
    let p = |x: f32, y: f32| at + vec2(x, y) * kk;
    let w = 1.5 * kk;
    match kind {
        0 => b.polyline(&[p(0.0, 4.0), p(9.0, -4.0), p(16.0, -4.0)], w, ink),
        1 => {
            b.segment(p(0.0, -4.0), p(0.0, 4.0), w, ink, false);
            b.segment(p(16.0, -4.0), p(16.0, 4.0), w, ink, false);
            let mut wave = [Pos2::ZERO; 17];
            for (i, q) in wave.iter_mut().enumerate() {
                let t = i as f32 / 16.0;
                *q = p(
                    1.0 + 14.0 * t,
                    -3.2 * cantus_dsp::math::sin(std::f32::consts::TAU * t),
                );
            }
            b.polyline(&wave, w, ink);
        }
        _ => {
            b.segment(p(4.0, -6.0), p(4.0, 6.0), w, ink, false);
            b.polyline(&[p(1.0, -3.0), p(4.0, -6.0), p(7.0, -3.0)], w, ink);
            b.polyline(&[p(1.0, 3.0), p(4.0, 6.0), p(7.0, 3.0)], w, ink);
        }
    }
}

/// A small ring's well, at its cell's foot.
fn small_value(rect: Rect, _s: &Style) -> Rect {
    let kk = rect.width() / SMALL_W;
    Rect::from_min_size(
        pos2(rect.center().x - 31.0 * kk, rect.top() + 114.0 * kk),
        vec2(62.0, 20.0) * kk,
    )
}

/// A hero's well, under its dial.
fn hero_value(rect: Rect, _s: &Style) -> Rect {
    let kk = rect.width() / HERO_W;
    Rect::from_min_size(
        pos2(rect.center().x - 50.0 * kk, rect.top() + 152.0 * kk),
        vec2(100.0, 28.0) * kk,
    )
}

/// A small ring: its name over it (with the mark of its part of the ribbon, if any), the
/// ring, its readout in a well.
#[allow(clippy::too_many_arguments)]
fn small(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &VibransInk,
    (key, pill, label, mark): (
        &'static str,
        controls::Pill<'_>,
        &'static str,
        Option<usize>,
    ),
    cx: f32,
) -> Rect {
    let r = m.r(cx - SMALL_W * 0.5, SMALL_Y, SMALL_W, SMALL_H);
    let paint = |b: &mut Brush, rect: Rect, s: &Style, st: State, l: &CellLook<'_>| {
        let Some(kl) = bd::look(l) else {
            return;
        };
        let kk = rect.width() / SMALL_W;
        let top = Rect::from_min_size(rect.min, vec2(rect.width(), 16.0 * kk));
        let used = Words::label(10.5, p.label).caps(1.26).put_in(
            b,
            s,
            m.tk,
            top.translate(vec2(if mark.is_some() { 10.0 * kk } else { 0.0 }, 0.0)),
            egui::Align::Center,
            Src::Key(label),
        );
        if let Some(kind) = mark {
            glyph(
                b,
                kind,
                pos2(used.left() - 22.0 * kk, used.center().y),
                p.acc_t,
                kk,
            );
        }
        let c = pos2(rect.center().x, rect.top() + SMALL_C * kk);
        let rr = SMALL_R * kk;
        let from = if (kl.default - 0.5).abs() < 0.02 {
            0.5
        } else {
            0.0
        };
        part::ring(
            b,
            c,
            rr,
            kl.value,
            from,
            3.4 * kk,
            &ring_ink(p, st.disabled),
            kk,
        );
        hover(b, c, rr, st, p, kk);
        let well = small_value(rect, s);
        part::well(b, well, 4.0 * kk, p.well, p.well_edge, p.white, kk);
        bd::readout(
            b,
            s,
            m,
            well,
            well.center().x + 4.0 * kk,
            l.value,
            &small_ink(p, false),
        );
        bd::marks(b, c, rr + 4.0 * kk, s, st, l);
    };
    bd::knob(ui, s, host, key, pill, r, small_value, &paint);
    r
}

/// A hero dial: the value ring inside a printed scale with its numbers, the name with its
/// mark above, the value large below.
#[allow(clippy::too_many_arguments)]
fn hero(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &VibransInk,
    (key, pill, label, mark): (&'static str, controls::Pill<'_>, &'static str, usize),
    cx: f32,
    scale: &[(f32, &str)],
) -> Rect {
    let r = m.r(cx - HERO_W * 0.5, 410.0, HERO_W, HERO_H);
    let paint = |b: &mut Brush, rect: Rect, s: &Style, st: State, l: &CellLook<'_>| {
        let Some(kl) = bd::look(l) else {
            return;
        };
        let kk = rect.width() / HERO_W;
        let c = pos2(rect.center().x, rect.top() + 84.0 * kk);
        let rr = HERO_R * kk;
        part::scale(b, c, rr + 5.0 * kk, 21, p.scale, kk);
        let nums = Words::new(9.5, p.scale).mono();
        for &(v, word) in scale {
            let at = part::at(c, rr + 23.0 * kk, part::ang(v));
            let box_ = Rect::from_center_size(at, vec2(36.0, 14.0) * kk);
            nums.put_in(b, s, m.tk, box_, egui::Align::Center, Src::Str(word));
        }
        part::ring(
            b,
            c,
            rr,
            kl.value,
            0.0,
            5.0 * kk,
            &ring_ink(p, st.disabled),
            kk,
        );
        hover(b, c, rr, st, p, kk);
        let top = Rect::from_min_size(
            rect.min + vec2(12.0 * kk, 0.0),
            vec2(rect.width(), 20.0 * kk),
        );
        let used = Words::label(12.0, p.label).caps(1.92).put_in(
            b,
            s,
            m.tk,
            top,
            egui::Align::Center,
            Src::Key(label),
        );
        glyph(
            b,
            mark,
            pos2(used.left() - 26.0 * kk, used.center().y),
            p.acc_t,
            kk,
        );
        let well = hero_value(rect, s);
        part::well(b, well, 5.0 * kk, p.well, p.well_edge, p.white, kk);
        let ink = Readout {
            value: p.ink,
            unit: p.dim,
            size: 18.0,
            unit_size: 12.0,
        };
        bd::readout(b, s, m, well, well.center().x + 8.0 * kk, l.value, &ink);
        bd::marks(b, c, rr + 12.0 * kk, s, st, l);
    };
    bd::knob(ui, s, host, key, pill, r, hero_value, &paint);
    r
}

/// The vibrato: Rise under the rise, Rate under one cycle (or the note value with the
/// song's clock), Depth under the depth's arrow.
fn vibrato(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &VibransInk,
    hits: &mut Hits,
) {
    hits.rise = small(
        host,
        ui,
        s,
        m,
        p,
        ("rise", &modfx::ms_pill, "face.vibrans.rise", Some(0)),
        RISE_X,
    );
    let synced = modfx::synced(host);
    let rate_scale: [(f32, &str); 4] = if synced {
        [
            (0.0, modfx::DIV_NAMES[0]),
            (3.0 / 16.0, modfx::DIV_NAMES[3]),
            (11.0 / 16.0, modfx::DIV_NAMES[11]),
            (1.0, modfx::DIV_NAMES[16]),
        ]
    } else {
        // The rate's knob is logarithmic, 0.2 … 15 Hz.
        let at = |hz: f32| cantus_dsp::math::ln(hz / 0.2) / cantus_dsp::math::ln(75.0f32);
        [(0.0, "0.2"), (at(1.0), "1"), (at(5.0), "5"), (1.0, "15")]
    };
    let (key, pill): (_, controls::Pill<'_>) = if synced {
        ("div", &modfx::div_pill)
    } else {
        ("rate", &modfx::hz_pill)
    };
    hits.rate = hero(
        host,
        ui,
        s,
        m,
        p,
        (key, pill, "face.vibrans.rate", 1),
        RATE_X,
        &rate_scale,
    );
    hits.depth = hero(
        host,
        ui,
        s,
        m,
        p,
        ("depth", &cents_pill, "face.vibrans.depth", 2),
        DEPTH_X,
        &[
            (0.0, "0"),
            (0.25, "25"),
            // 50 sits under the title: its tick says it.
            (0.75, "75"),
            (1.0, "100"),
        ],
    );
}

fn cents_pill(v: f32, b: &mut String) {
    let _ = write!(b, "{v:.0} ct");
}

/// Output: the moving copy against the dry, and the level.
fn output(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &VibransInk,
    hits: &mut Hits,
) {
    hits.mix = small(
        host,
        ui,
        s,
        m,
        p,
        ("mix", &modfx::pct_pill, "face.vibrans.mix", None),
        834.0,
    );
    hits.out = small(
        host,
        ui,
        s,
        m,
        p,
        ("out", &modfx::db_pill, "face.vibrans.out", None),
        930.0,
    );
}
