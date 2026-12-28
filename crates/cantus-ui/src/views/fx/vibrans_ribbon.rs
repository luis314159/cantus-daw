//! Vibrans as **a pitch ribbon** (round 51, ADR 0190's way), polished on the approved board
//! `docs/round51/polish/vibrans-slate.png` (`tools/design/r51polish/vibrans.py`, build sheet
//! `vibrans-build.md`): one picture of a held note on a backlit LCD, and under it, in the same
//! glass, the controls that draw it.
//!
//! - **The ribbon** (`vibrans_ribbon_lcd.rs`): its two edges are the two channels' pitch, and
//!   the surface between them turns over where they cross. Its clock starts at the note; the
//!   rise, one cycle and the depth are measured in one line over the knobs that set them; the
//!   dry note is a straight line as strong as its share.
//! - **Where the note lies** (`vibrans_ribbon_geo.rs`): its scales and the measured cycle.
//! - **The lower glass** (`vibrans_ribbon_glass.rs`): the clock and the shape as keys, the six
//!   knobs, each in its printed scale over its well.
//!
//! The ribbon is drawn from the settings (what the vibrato *will* do to a note held from its
//! start); the beads where the unit is now and the note heard now come from its telemetry, one
//! reading for both. At rest, or bypassed, there are neither, and nothing asks for another
//! frame (ADR 0106).

use super::super::board::{Map, Words};
use super::super::host::FxHost;
use super::super::{frame, modfx};
use super::pitch_at;
use crate::kit::color::{mix, with_alpha};
use crate::kit::hint::{self, Caps};
use crate::kit::skin::boards::{VibransInk, VibransPal, VIBRANS_ROOMS};
use crate::kit::text::Src;
use crate::kit::{with_brush, Brush, Fill, State, Style};
use cantus_dsp::modfx_clock::tel;
use cantus_dsp::modfx_lfo::Rate;
use cantus_dsp::vibrans::{VibransSettings, T_PITCH, T_RISE};
use egui::{vec2, Align2, Color32, Pos2, Rect, Sense, Vec2};
use geo::{Geo, CY};
use std::fmt::Write as _;

#[path = "vibrans_ribbon_geo.rs"]
mod geo;
#[path = "vibrans_ribbon_glass.rs"]
mod glass;
#[path = "vibrans_ribbon_lcd.rs"]
mod lcd;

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
    /// The left bead's middle, where the unit is now (infinite with none).
    pub head: Pos2,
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
            head: Pos2::new(f32::INFINITY, f32::INFINITY),
        }
    }
}

/// What the ribbon remembers between frames.
#[derive(Debug, Default)]
pub struct Ribbon {
    pub hits: Hits,
    /// Whether the engine speaks: the beads and the note are only drawn while it does.
    live: modfx::Live,
    curves: geo::Curves,
    /// The rise and the depth the handle holds, before they are rounded.
    held: Option<(f32, f32)>,
    /// Words with numbers are written here (no allocation once it has grown).
    buf: String,
}

impl Ribbon {
    /// Whether anything on the face moves with the sound (its window asks for the next frame).
    pub fn moving(&self) -> bool {
        self.live.moving()
    }

    /// Hold the reading `t` as now, for a picture with no engine.
    pub fn pin(&mut self, t: &[f32; 64]) {
        self.live.pin(t);
    }
}

/// What the unit says of itself now, while it hears something.
#[derive(Copy, Clone, Debug)]
struct Now {
    /// The left's and the right's place in the LFO's cycle.
    phase: [f64; 2],
    /// How much of the depth has arrived, 0 … 1.
    rise: f32,
    /// The note heard, Hz (0: none).
    hz: f32,
}

/// Under this level (dB) at its input, the unit hears nothing.
const SILENT_DB: f32 = -120.0;
/// The LCD on the board.
const LCD: (f32, f32, f32, f32) = (28.0, 68.0, 944.0, 292.0);
/// The top row's baseline, and between a number and its unit.
const TITLE: f32 = 58.0;
const UNIT_GAP: f32 = 3.2;

/// Everything the ribbon draws and reaches, in `body`.
pub(super) fn body_ui(
    host: &mut dyn FxHost,
    st: &mut super::State,
    ui: &mut egui::Ui,
    s: &Style,
    body: Rect,
    tel: &[f32; 64],
    vs: &VibransSettings,
) {
    let m = Map::of(body);
    // The unit's accent, never the theme's modulation hue (round 32), at the board's scale.
    let s = modfx::body(s).scaled(m.k);
    let p = VibransPal::pick(&VIBRANS_ROOMS, &crate::kit::tokens::current());
    let rb = &mut st.ribbon;
    let clock = ui.input(|i| i.time);
    let shown = rb.live.take(tel, clock, host.bypassed() == Some(true));
    let now = (shown && tel[tel::IN_PEAK] > SILENT_DB).then_some(Now {
        phase: [tel[tel::PHASE_L], tel[tel::PHASE_R]].map(f64::from),
        rise: tel[T_RISE],
        hz: tel[T_PITCH],
    });
    let hz = match vs.lfo.rate {
        Rate::Hz(hz) => hz,
        Rate::Beats(beats) => {
            f64::from(modfx::tempo_now(host, tel, shown)) / (60.0 * beats.max(1e-3))
        }
    };
    let g = Geo::of(vs, hz);
    rb.curves.lay(vs, &g, &m);
    let (x, y, w, h) = LCD;
    rb.hits.ribbon = m.r(x, y, w, h);
    st.display = Some(rb.hits.ribbon);
    with_brush(&ui.painter_at(body), |b| {
        b.rect(b.snap_rect(body), Fill::Solid(p.deck));
        rb.hits.note = card(b, &s, &m, &p, vs, now, &mut rb.buf);
        rb.hits.head = lcd::lcd(b, &s, &m, &p, vs, &g, now, &rb.curves, &mut rb.buf);
        glass::plate(b, &s, &m, &p);
    });
    rb.hits.handle = handle(host, ui, &s, &m, &p, vs, &g, &mut rb.held);
    glass::motion(host, ui, &s, &m, &p, &mut rb.hits);
    glass::dials(host, ui, &s, &m, &p, &mut rb.hits);
    if ui.rect_contains_pointer(rb.hits.note) {
        hint::set_text(
            ui.ctx(),
            frame::tr("face.vibrans.note"),
            frame::tr("face.vibrans.note_tip"),
            Caps::NONE,
        );
    }
}

/// White on a part's upper edge: its light, `dark` strong in the dark rooms, `light` on Paper.
fn light(p: &VibransInk, dark: f32, light: f32) -> Color32 {
    with_alpha(p.white, if p.light { light } else { dark })
}

/// A soft light round `c`, from the edge of a dot `r` wide to `reach` past it.
fn halo(b: &mut Brush, c: Pos2, r: f32, reach: f32, ink: Color32) {
    let far = r + reach;
    let stops = [
        (0.0, ink),
        (r / far, ink.gamma_multiply(0.7)),
        (1.0, Color32::TRANSPARENT),
    ];
    let around = Rect::from_center_size(c, Vec2::splat(2.0 * far + 2.0));
    b.radial(around, c, Vec2::splat(far), &stops, 10);
}

/// The instrument's one card: its title, the lines' keys and the note heard now. Where the
/// note's well is.
fn card(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &VibransInk,
    vs: &VibransSettings,
    now: Option<Now>,
    buf: &mut String,
) -> Rect {
    let k = m.k;
    let r = m.r(16.0, 38.0, 968.0, 566.0);
    let radius = m.s(7.0);
    let under = Fill::Solid(with_alpha(p.black, p.shade));
    b.rrect_soft(r.translate(vec2(0.0, 2.0 * k)), radius, under, 6.0 * k);
    let paint = Fill::V(mix(p.card, p.white, 0.05), mix(p.card, p.black, 0.10));
    b.rrect(r, radius, paint);
    b.rrect_stroke(r, radius, k, p.edge);
    let (left, right) = (m.p(22.0, 0.0).x, m.p(978.0, 0.0).x);
    b.hline(left, right, m.p(0.0, 39.4).y, k, light(p, 0.10, 0.8));
    b.rrect(m.r(28.0, 48.0, 3.0, 11.0), m.s(1.2), Fill::Solid(p.acc));
    let title = Words::new(11.5, p.label).strong().caps(1.495);
    title.run(b, s, m, (38.0, TITLE), Src::Key("face.vibrans.title"));
    // The note heard now, live; a dash when none is.
    let well = m.r(838.0, 43.0, 134.0, 21.0);
    b.rrect(well, m.s(4.0), Fill::Solid(p.well));
    b.rrect_stroke(well, m.s(4.0), k, p.well_edge);
    let end = Align2::RIGHT_CENTER;
    if let Some(hz) = now.map(|n| n.hz).filter(|hz| *hz > 0.0) {
        let (name, octave) = note_of(hz);
        buf.clear();
        let _ = write!(buf, "{name}{octave}");
        let words = Words::new(13.0, p.ink).mono_semibold();
        words.run(b, s, m, (850.0, TITLE), Src::Str(buf));
        let unit = Words::new(11.0, p.dim);
        let from = 962.0 - unit.width(b, s, m, Src::Str("Hz"));
        unit.run(b, s, m, (from, TITLE), Src::Str("Hz"));
        buf.clear();
        let _ = write!(buf, "{hz:.1}");
        let words = Words::new(12.0, p.dim).mono_strong();
        let at = (from - UNIT_GAP, TITLE);
        words.put(b, s, m, at, 70.0, end, Src::Str(buf));
    } else {
        let words = Words::new(13.0, p.dim).mono_strong();
        let mid = Align2::CENTER_CENTER;
        words.put(b, s, m, (905.0, TITLE), 60.0, mid, Src::Str("\u{2014}"));
    }
    // Before it, its name; before that the keys, from the right: the dry note only when it is
    // heard, then the two channels.
    let heard = Words::new(11.5, p.dim);
    let key = Src::Key("face.vibrans.heard");
    heard.put(b, s, m, (828.0, TITLE), 160.0, end, key);
    let mut x = 828.0 - heard.width(b, s, m, key) - 30.0;
    let words = Words::new(11.5, p.label);
    for (ink, key, shown) in [
        (p.l_ink, "face.vibrans.dry", vs.mix < 1.0),
        (p.wave2, "face.vibrans.right", true),
        (p.wave, "face.vibrans.left", true),
    ] {
        if !shown {
            continue;
        }
        let from = x - words.width(b, s, m, Src::Key(key));
        words.run(b, s, m, (from, TITLE), Src::Key(key));
        let (x0, x1) = (m.p(from - 20.0, 0.0).x, m.p(from - 8.0, 0.0).x);
        b.hline(x0, x1, m.p(0.0, TITLE - 4.0).y, 3.0 * k, ink);
        x = from - 38.0;
    }
    well
}

/// The note nearest `hz` (A4 = 440 Hz) and its octave.
/// The sharp is written `#`, as `note_names` writes it: the interface's fonts have no `♯`
/// (`font_coverage`).
pub fn note_of(hz: f32) -> (&'static str, i32) {
    const NAMES: [&str; 12] = [
        "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
    ];
    let midi = (69.0 + 12.0 * cantus_dsp::math::log2(hz / 440.0)).round() as i32;
    (NAMES[midi.rem_euclid(12) as usize], midi.div_euclid(12) - 1)
}

/// The handle at the rise's end and the depth's top: across sets the rise, up and down the
/// depth, both in one step of undo. Where it is taken.
#[allow(clippy::too_many_arguments)]
fn handle(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &VibransInk,
    vs: &VibransSettings,
    g: &Geo,
    held: &mut Option<(f32, f32)>,
) -> Rect {
    let k = m.k;
    let at = m.p(g.x(g.rise), CY - g.reach);
    let r = Rect::from_center_size(at, vec2(20.0, 20.0) * k);
    let resp = ui.interact(r, ui.id().with("vibrans-handle"), Sense::click_and_drag());
    if resp.dragged() {
        let d = resp.drag_delta() / k;
        // Held unrounded: a point is less than a cent, and a slow drag must add up.
        let (rise, depth) = held.get_or_insert((vs.rise_ms, vs.depth_cents));
        if d.x != 0.0 {
            *rise = (*rise + d.x * g.ms_a_point()).clamp(0.0, 2000.0);
            if rise.round() != vs.rise_ms {
                host.set("rise", rise.round(), Some("handle"));
            }
        }
        if d.y != 0.0 {
            *depth = (*depth - d.y / g.k).clamp(0.0, 100.0);
            if depth.round() != vs.depth_cents {
                host.set("depth", depth.round(), Some("handle"));
            }
        }
    }
    if resp.drag_stopped() {
        *held = None;
        host.end_gesture();
    }
    if resp.double_clicked() {
        let def = |key| host.spec().kind.param(key).map_or(0.0, |i| i.default);
        let to = [("rise", def("rise")), ("depth", def("depth"))];
        if to.iter().any(|(key, v)| host.spec().get(key) != *v) {
            host.set_many(&to, "cmd.vibrans_handle");
        }
    }
    let st = State::of(&resp, false);
    with_brush(ui.painter(), |b| {
        b.dot(at, 8.5 * k, with_alpha(p.wave, 0.28));
        if st.hovered || st.active {
            b.circle_stroke(at, 9.5 * k, k, with_alpha(p.wave, 0.8));
        }
        b.dot(at, 5.0 * k, p.white);
        b.circle_stroke(at, 5.0 * k, 2.4 * k, p.acc);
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
    r
}
