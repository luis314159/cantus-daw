//! The cabinet of Arca's face of round 51 ([`super::lid`]), once and front on: the box
//! chosen with its speakers behind the cloth, the one the microphone faces seen through a
//! cut in it, the microphone on its cone from the cap to the edge; under it the position's
//! scale, the side view with the distance from the grille (1 to 30 cm) and the response the
//! choice makes, as the DSP designs it (`cab::design_db`).
//!
//! The microphone is dragged on the cone, along either scale or by its two readings, which
//! are the kit's cells (the wheel, typing, reset, their menus, learn, modulation).

use super::super::board::{self as bd, Map, Words};
use super::super::host::FxHost;
use super::super::{controls, frame, modfx};
use super::cab::{cab_settings, load_file};
use super::lid_chassis::{choice, key, Plot};
use super::lid_parts::{self as lp, caps, mono, mono_semibold, put, sans, strong, text_w, Ink};
use super::words;
use crate::kit::cell::CellLook;
use crate::kit::color::{mix, with_alpha};
use crate::kit::hint::{self, Caps};
use crate::kit::text::{Src, UNIT_GAP};
use crate::kit::{with_brush, Brush, Fill, State as KitState, Style};
use cantus_dsp::arca::cab::{design_db, CabSettings, Mic};
use egui::{vec2, Align2, Pos2, Rect, Sense, Vec2};

/// The cabinet's window (board).
pub const PANEL: (f32, f32, f32, f32) = (910.0, 46.0, 398.0, 662.0);

/// Where the panel's controls were drawn last frame (tests point at them).
#[derive(Copy, Clone, Debug)]
pub struct Hits {
    /// The cabinet's list.
    pub field: Rect,
    pub mics: [Rect; 3],
    /// The miked cone: its centre and its radius (none without a cabinet of Arca's).
    pub cone: Option<(Pos2, f32)>,
    /// The position's scale and the side view's: from their first mark to their last.
    pub position: Rect,
    pub distance: Rect,
    /// The two readings.
    pub readings: [Rect; 2],
}

impl Default for Hits {
    fn default() -> Self {
        Hits {
            field: Rect::NOTHING,
            mics: [Rect::NOTHING; 3],
            cone: None,
            position: Rect::NOTHING,
            distance: Rect::NOTHING,
            readings: [Rect::NOTHING; 2],
        }
    }
}

/// The response drawn, designed once for its settings.
#[derive(Debug)]
pub struct Response {
    of: Option<CabSettings>,
    db: [f32; Response::N],
}

impl Default for Response {
    fn default() -> Self {
        Response {
            of: None,
            db: [0.0; Response::N],
        }
    }
}

impl Response {
    const N: usize = 121;
    /// Its span (Hz).
    const HZ: (f32, f32) = (50.0, 20_000.0);

    fn hz(i: usize) -> f32 {
        let (a, z) = Response::HZ;
        a * (z / a).powf(i as f32 / (Response::N - 1) as f32)
    }

    /// The response of `set`, 0 dB its mean between 100 Hz and 5 kHz (as the DSP levels the
    /// impulse it makes of it).
    fn at(&mut self, set: &CabSettings) -> &[f32; Response::N] {
        if self.of != Some(*set) {
            let (mut sum, mut n) = (0.0f32, 0usize);
            for (i, d) in self.db.iter_mut().enumerate() {
                let hz = Response::hz(i);
                *d = design_db(set, hz);
                if (100.0..=5_000.0).contains(&hz) {
                    sum += *d;
                    n += 1;
                }
            }
            let mean = sum / n.max(1) as f32;
            for d in &mut self.db {
                *d -= mean;
            }
            self.of = Some(*set);
        }
        &self.db
    }
}

// ---- the box ---------------------------------------------------------------------------

/// A cabinet's front on the board: its box, its speakers' centres and their radius. The
/// first speaker is the one the microphone faces.
struct Front {
    at: (f32, f32, f32, f32),
    speakers: &'static [(f32, f32)],
    r: f32,
}

/// Arca's five cabinets, by the choice's number (1 … 5).
fn front(choice: usize) -> Option<Front> {
    const FOUR: &[(f32, f32)] = &[
        (1055.5, 223.5),
        (1162.5, 223.5),
        (1055.5, 330.5),
        (1162.5, 330.5),
    ];
    Some(match choice {
        1 => Front {
            at: (960.0, 150.0, 298.0, 254.0),
            speakers: &[(1109.0, 277.0)],
            r: 97.0,
        },
        2 => Front {
            at: (944.0, 159.0, 330.0, 236.0),
            speakers: &[(1036.5, 277.0), (1181.5, 277.0)],
            r: 65.0,
        },
        3 | 4 => Front {
            at: (982.0, 150.0, 254.0, 254.0),
            speakers: FOUR,
            r: 47.0,
        },
        5 => Front {
            at: (987.0, 150.0, 244.0, 254.0),
            speakers: &[
                (1058.0, 223.5),
                (1160.0, 223.5),
                (1058.0, 330.5),
                (1160.0, 330.5),
            ],
            r: 43.0,
        },
        _ => return None,
    })
}

/// How far the piping stands inside the box, and the cloth inside it.
const CLOTH: f32 = 20.0;

/// The box, its cloth and its speakers, without the microphone (baked): the tolex, the
/// cream piping, the woven cloth, the other speakers behind it, the miked one through its
/// cut.
pub fn lines(b: &mut Brush, m: &Map, i: &Ink, choice: usize) {
    let (k, p) = (m.k, &i.p);
    let Some(f) = front(choice) else {
        return;
    };
    let (x, y, w, h) = f.at;
    let r = m.r(x, y, w, h);
    b.rrect(r, 10.0 * k, Fill::V(p.tolex0, p.tolex1));
    b.rrect_stroke(r, 10.0 * k, 1.2 * k, p.black);
    let piping = with_alpha(p.cream, 0.85);
    b.rrect_stroke(r.shrink(8.0 * k), 8.0 * k, 1.6 * k, piping);
    let cloth = r.shrink(CLOTH * k);
    b.rrect(cloth, 4.0 * k, Fill::Solid(p.cloth));
    for &(cx, cy) in f.speakers.iter().skip(1) {
        let c = m.p(cx, cy);
        let dark = |ink, t| mix(p.cloth, ink, t);
        b.circle(c, (f.r + 4.0) * k, Fill::Solid(dark(p.frame, 0.55)));
        b.circle(c, f.r * k, Fill::Solid(dark(p.cone2, 0.45)));
        b.circle_stroke(c, f.r * 0.75 * k, k, dark(p.rib, 0.5));
        b.circle(c, f.r * 0.22 * k, Fill::Solid(dark(p.dust1, 0.5)));
    }
    // The weave: fine diagonal threads, each cut at the cloth's edges.
    let thread = with_alpha(p.thread, 0.45);
    let (cw, ch) = (w - 2.0 * CLOTH, h - 2.0 * CLOTH);
    let o = m.p(x + CLOTH, y + CLOTH);
    let mut at = 4.0 - ch;
    while at < cw {
        let (t0, t1) = ((-at).max(0.0), (cw - at).min(ch));
        if t1 > t0 {
            let (a, z) = (vec2(at + t0, t0) * k, vec2(at + t1, t1) * k);
            b.segment(o + a, o + z, 0.8 * k, thread, false);
        }
        at += 4.0;
    }
    let (cx, cy) = f.speakers[0];
    let (c, r) = (m.p(cx, cy), f.r * k);
    b.circle(c, r + 4.0 * k, Fill::Solid(p.frame));
    let stops = [(0.0, p.cone0), (0.55, p.cone1), (1.0, p.cone2)];
    lp::disc(b, c, r, c, r, &stops);
    for ring in [0.92, 0.75, 0.55] {
        b.circle_stroke(c, r * ring, k, with_alpha(p.rib, 0.7));
    }
    let cap = r * 0.22;
    lp::disc(b, c, cap, c, cap, &[(0.0, p.dust0), (1.0, p.dust1)]);
    b.circle_stroke(c, cap, 0.8 * k, p.black);
}

/// The microphone on the cone, front on, as its kind has it, on its boom.
fn microphone(b: &mut Brush, m: &Map, i: &Ink, f: &Front, set: &CabSettings) {
    let (k, p) = (m.k, &i.p);
    let (cx, cy) = f.speakers[0];
    let at = m.p(cx + set.position.clamp(0.0, 1.0) * f.r, cy);
    // On a smaller speaker the microphone is drawn smaller, as the speaker is.
    let z = (f.r / 97.0).max(0.72) * k;
    let (x, y, w, h) = f.at;
    let foot = m.p(x + w - 30.0, y + h - 26.0);
    let away = (foot - at).normalized();
    b.segment(at + away * 14.0 * z, foot, 4.0 * z, p.arm, true);
    let light = at + vec2(-3.0, -4.0) * z;
    let metal = [(0.0, p.mic0), (1.0, p.mic1)];
    match set.mic {
        Mic::Ribbon => {
            let head = Rect::from_center_size(at, vec2(20.0, 34.0) * z);
            b.rrect(head, 6.0 * z, Fill::V(p.mic0, p.mic1));
            b.rrect_stroke(head, 6.0 * z, k, p.jack_edge);
            let mesh = head.shrink(3.5 * z);
            b.rrect(mesh, 3.0 * z, Fill::Solid(p.mesh));
            b.vline(
                at.x,
                mesh.top() + 3.0 * z,
                mesh.bottom() - 3.0 * z,
                2.0 * z,
                p.mic0,
            );
        }
        kind => {
            let big = kind == Mic::Condenser;
            let r = if big { 17.0 } else { 14.0 } * z;
            lp::disc(b, at, r, light, 1.4 * r, &metal);
            b.circle_stroke(at, r, k, p.jack_edge);
            let mesh = if big { 12.0 } else { 8.0 } * z;
            b.circle(at, mesh, Fill::Solid(p.mesh));
            if big {
                b.circle(at, 3.4 * z, Fill::Solid(p.mic0));
            }
        }
    }
    b.circle_stroke(at, 22.0 * z, 1.6 * k, with_alpha(p.copper, 0.8));
}

/// In the box's place when there is none: the amp's speaker jack, or the file's name, and a
/// line that says so.
fn no_box(b: &mut Brush, s: &Style, m: &Map, i: &Ink, file: Option<&str>, choice: usize) {
    let (k, p) = (m.k, &i.p);
    let c = m.p(1109.0, 252.0);
    let mid = Align2::CENTER_CENTER;
    let note = if choice == 6 {
        let word = strong(16.0, p.copper, 0.0);
        let name = file.map_or(Src::Key("fx.arca.cab.6"), Src::Str);
        word.put(b, s, m, (1109.0, 258.0), 350.0, mid, name);
        if file.is_some() {
            "arca.cab.file_own_mic"
        } else {
            "arca.cab.file_none"
        }
    } else {
        lp::disc(
            b,
            c,
            30.0 * k,
            c,
            30.0 * k,
            &[(0.0, p.jack0), (1.0, p.jack1)],
        );
        b.circle_stroke(c, 30.0 * k, k, p.jack_edge);
        b.circle(c, 14.0 * k, Fill::Solid(p.hole));
        b.circle_stroke(c, 21.0 * k, k, p.jack_edge);
        "arca.cab.none"
    };
    let y = if choice == 6 { 284.0 } else { 310.0 };
    let word = sans(13.0, p.w_ink);
    word.put(b, s, m, (1109.0, y), 380.0, mid, Src::Key(note));
}

// ---- the two scales --------------------------------------------------------------------

/// The position's scale on the board: from the cap to the edge, and its height — its
/// reading over it clear of the tallest box.
const POSITION: (f32, f32, f32) = (1109.0, 1206.0, 431.0);
/// The side view's scale: 1 to 30 cm, and its height.
const DISTANCE: (f32, f32, f32) = (976.0, 1284.0, 504.0);
/// The readings' size.
const READ: f32 = 12.0;

/// The distance `cm` on the side view's scale (a log one), and back.
fn distance_x(cm: f32) -> f32 {
    let (a, z, _) = DISTANCE;
    a + (z - a) * cm.clamp(1.0, 30.0).ln() / 30f32.ln()
}
fn distance_cm(x: f32) -> f32 {
    let (a, z, _) = DISTANCE;
    (((x - a) / (z - a)).clamp(0.0, 1.0) * 30f32.ln()).exp()
}

fn position_x(v: f32) -> f32 {
    let (a, z, _) = POSITION;
    a + (z - a) * v.clamp(0.0, 1.0)
}

/// One of the two readings as its cell draws it: its key, where its scale has a value (its
/// place in the parameter's range), and its words.
struct Reading {
    key: &'static str,
    tip: &'static str,
    x: fn(f32) -> f32,
    y: f32,
    pill: fn(f32, &mut String),
}

static READINGS: [Reading; 2] = [
    Reading {
        key: "micpos",
        tip: "arca.cab.cone_tip",
        x: position_x,
        y: POSITION.2,
        pill: modfx::pct_pill,
    },
    Reading {
        key: "micdist",
        tip: "arca.cab.side_tip",
        x: |t| distance_x(1.0 + 29.0 * t),
        y: DISTANCE.2,
        pill: cm_pill,
    },
];

fn cm_pill(v: f32, b: &mut String) {
    use std::fmt::Write as _;
    let _ = write!(b, "{v:.1} cm");
}

/// Where the readings stand on the board, by their values (each `x, y, w, h`, its words on
/// the baseline 4 points over its foot), and where the distance's word starts.
fn readings(
    ctx: &egui::Context,
    s: &Style,
    m: &Map,
    i: &Ink,
    set: &CabSettings,
) -> ([(f32, f32, f32, f32); 2], f32) {
    let num = mono_semibold(READ, i.p.copper_hi);
    let wide = |text: &str| {
        let (a, u) = bd::split(text);
        text_w(ctx, s, m, &num, Src::Str(a)) + UNIT_GAP + text_w(ctx, s, m, &num, Src::Str(u))
    };
    let text = |r: &Reading, v: f32| {
        let mut t = String::new();
        (r.pill)(v, &mut t);
        t
    };
    // The position's over its handle.
    let w = wide(&text(&READINGS[0], set.position)) + 8.0;
    let position = (
        position_x(set.position) - w * 0.5,
        POSITION.2 - 24.0,
        w,
        18.0,
    );
    // The distance's beside its handle, held inside the scale's end.
    let label = text_w(
        ctx,
        s,
        m,
        &caps(11.0, i.p.w_dim, 0.08),
        Src::Key("arca.cab.distance"),
    );
    let w = wide(&text(&READINGS[1], set.distance_cm)) + 8.0;
    let all = label + 2.0 + w;
    let x = (distance_x(set.distance_cm) + 14.0).min(DISTANCE.1 - all + 4.0);
    let distance = (x + label + 2.0, DISTANCE.2 - 26.0, w, 18.0);
    ([position, distance], x)
}

/// A reading's cell: every gesture the kit has, its modulation shown along its scale.
#[allow(clippy::too_many_arguments)]
fn cell(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    i: &Ink,
    read: &Reading,
    at: (f32, f32, f32, f32),
    on: bool,
) -> Rect {
    let r = m.r(at.0, at.1, at.2, at.3);
    let spec = host.spec();
    let Some(info) = spec.param(read.key) else {
        return r;
    };
    let v = spec.get(read.key);
    let paint = |b: &mut Brush, r: Rect, s: &Style, st: KitState, l: &CellLook<'_>| {
        let ink = if on { i.p.copper_hi } else { i.p.w_dim };
        let num = mono_semibold(READ, ink);
        if on && (st.hovered || st.active) {
            b.rrect(r, 3.0 * m.k, Fill::Solid(with_alpha(ink, 0.12)));
        }
        let base = (at.0 + at.2 * 0.5, at.1 + at.3 - 4.0);
        lp::reading(b, s, m, (&num, &num), base, Align2::CENTER_CENTER, l.value);
        if on {
            travel(b, s, m, read, l);
        }
        if st.focused {
            crate::kit::focus_ring(b, r, 3.0 * m.k, s);
        }
    };
    let mut c = bd::at(ui, r);
    let out = controls::Cell::param(info, v)
        .size(controls::Size::M)
        .format(&read.pill)
        .face(controls::Face {
            size: r.size() / s.k,
            value: |r, _| r,
            paint: &paint,
        })
        .show_in(&mut c, s, host, read.key);
    if let Some(v) = out.changed {
        host.set(read.key, v, Some(read.key));
    }
    if out.done {
        host.end_gesture();
    }
    if out.resp.hovered() && !out.resp.dragged() {
        let name = frame::tr(info.label_key);
        hint::set_text(ui.ctx(), name, frame::tr(read.tip), Caps::PARAM);
    }
    r
}

/// The modulation arriving at a scale: each source's reach as a line under it, and where
/// the parameter is now.
fn travel(b: &mut Brush, s: &Style, m: &Map, read: &Reading, l: &CellLook<'_>) {
    let Some(kl) = bd::look(l) else {
        return;
    };
    let to = |t: f32| (read.x)(t.clamp(0.0, 1.0));
    for (n, (depth, ink)) in kl.rings.iter().enumerate() {
        let y = read.y + 6.5 + 3.0 * n as f32;
        let (a, z) = (m.p(to(kl.value), y), m.p(to(kl.value + depth), y));
        b.segment(a, z, 2.0 * m.k, *ink, true);
    }
    if let Some(live) = kl.live {
        b.circle(m.p(to(live), read.y), 2.4 * m.k, Fill::Solid(s.t.hue_mod));
    }
}

/// The microphone dragged: across the cone (the position), along either scale. One undo
/// step a gesture; a double-click takes it back to its default.
fn drag(host: &mut dyn FxHost, ui: &mut egui::Ui, m: &Map, h: &Hits) {
    let Some((c, r)) = h.cone else {
        return;
    };
    let cone = Rect::from_center_size(c, Vec2::splat(2.0 * r));
    let grow = vec2(8.0, 0.0) * m.k;
    let places = [
        ("arca-lid-cone", cone, 0),
        ("arca-lid-position", h.position.expand2(grow), 0),
        ("arca-lid-distance", h.distance.expand2(grow), 1),
    ];
    for (n, (id, rect, which)) in places.into_iter().enumerate() {
        let resp = ui.interact(rect, ui.id().with(id), Sense::click_and_drag());
        let read = &READINGS[which];
        let held = resp.is_pointer_button_down_on();
        if let Some(at) = resp.interact_pointer_pos().filter(|_| held) {
            // The pointer on the board: how far along its scale.
            let x = |a: f32, z: f32, r: Rect| a + (z - a) * (at.x - r.left()) / r.width();
            let v = match n {
                0 => ((at - c).length() / r).clamp(0.0, 1.0),
                1 => x(0.0, 1.0, h.position).clamp(0.0, 1.0),
                _ => distance_cm(x(DISTANCE.0, DISTANCE.1, h.distance)),
            };
            let steps = if which == 0 { 100.0 } else { 10.0 };
            let v = (v * steps).round() / steps;
            if (v - host.spec().get(read.key)).abs() > 1e-4 {
                host.set(read.key, v, Some("arca-mic"));
            }
        }
        if resp.drag_stopped() || resp.clicked() {
            host.end_gesture();
        }
        if resp.double_clicked() {
            let default = host.spec().param(read.key).map(|p| p.default);
            if let Some(v) = default.filter(|v| *v != host.spec().get(read.key)) {
                host.set(read.key, v, None);
            }
        }
        if resp.hovered() {
            let name = if which == 0 {
                "fx.arca.micpos"
            } else {
                "fx.arca.micdist"
            };
            let tip = frame::tr(read.tip);
            hint::set_text(ui.ctx(), frame::tr(name), tip, Caps::NONE);
        }
    }
}

/// The position's scale under the box.
fn position(b: &mut Brush, s: &Style, m: &Map, i: &Ink, set: &CabSettings, on: bool) {
    let (k, p) = (m.k, &i.p);
    let (a, z, y) = POSITION;
    scale(b, m, i, (a, z, y), [a, (a + z) * 0.5, z].into_iter());
    let word = caps(11.0, p.w_dim, 0.08);
    let mid = Align2::CENTER_CENTER;
    put(b, s, m, &word, (a, y + 18.0), mid, Src::Key("arca.cab.cap"));
    put(
        b,
        s,
        m,
        &word,
        (z, y + 18.0),
        mid,
        Src::Key("arca.cab.edge"),
    );
    let at = (a - 14.0, y + 4.0);
    let name = Src::Key("arca.cab.position");
    put(b, s, m, &word, at, Align2::RIGHT_CENTER, name);
    let ink = if on { p.copper } else { p.w_dim };
    let c = m.p(position_x(set.position), y);
    b.circle(c, 5.0 * k, Fill::Solid(ink));
}

/// A scale's line and its marks.
fn scale(
    b: &mut Brush,
    m: &Map,
    i: &Ink,
    (a, z, y): (f32, f32, f32),
    marks: impl Iterator<Item = f32>,
) {
    let (k, ink) = (m.k, i.p.w_dim);
    b.segment(m.p(a, y), m.p(z, y), 1.2 * k, ink, false);
    for x in marks {
        b.segment(m.p(x, y - 4.0), m.p(x, y + 4.0), 1.2 * k, ink, false);
    }
}

/// The microphone from the side: how far it stands from the grille, on a log scale whose
/// unit the reading over it carries. `word` is where the distance's name starts.
fn side(b: &mut Brush, s: &Style, m: &Map, i: &Ink, set: &CabSettings, on: bool, word: f32) {
    let (k, p) = (m.k, &i.p);
    let name = caps(11.0, p.w_dim, 0.08);
    let left = Align2::LEFT_CENTER;
    put(
        b,
        s,
        m,
        &name,
        (924.0, 468.0),
        left,
        Src::Key("arca.cab.side"),
    );
    let back = m.r(930.0, 484.0, 12.0, 40.0);
    b.rrect(back, 2.0 * k, Fill::Solid(p.cloth));
    b.rrect_stroke(back, 2.0 * k, 0.8 * k, p.black);
    let horn = [
        (942.0, 490.0),
        (964.0, 478.0),
        (964.0, 530.0),
        (942.0, 518.0),
    ];
    b.polyline(&horn.map(|(x, y)| m.p(x, y)), 1.2 * k, p.w_dim);
    let (a, _, y) = DISTANCE;
    let marks = [1.0, 3.0, 10.0, 30.0];
    scale(b, m, i, DISTANCE, marks.into_iter().map(distance_x));
    let figure = mono(11.0, p.w_dim);
    for (cm, text) in marks.into_iter().zip(["1", "3", "10", "30"]) {
        let at = (distance_x(cm), y + 18.0);
        put(b, s, m, &figure, at, Align2::CENTER_CENTER, Src::Str(text));
    }
    let at = (word, y - 12.0);
    put(b, s, m, &name, at, left, Src::Key("arca.cab.distance"));
    let c = m.p(distance_x(set.distance_cm), y);
    if on {
        b.segment(m.p(a, y), c, 3.0 * k, p.copper, false);
    }
    let r = 7.0 * k;
    lp::disc(b, c, r, c, r, &[(0.0, p.mic0), (1.0, p.mic1)]);
    let ring = if on { p.copper } else { p.w_dim };
    b.circle_stroke(c, r, 1.6 * k, ring);
}

/// The response's plot. No cabinet passes its top: 11 dB over the mean at the most.
const RESPONSE: Plot = Plot {
    x: (958.0, 1288.0),
    y: (574.0, 680.0),
    hz: Response::HZ,
    db: (12.0, -30.0),
};

/// The response the choice makes: Arca's cabinet as designed; flat without one. A file
/// brings its own, which nothing here has measured: no curve is drawn for it.
fn response(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    i: &Ink,
    res: &mut Response,
    set: &CabSettings,
    choice: usize,
) {
    let p = &i.p;
    let name = caps(11.0, p.w_dim, 0.08);
    let at = (924.0, 564.0);
    put(
        b,
        s,
        m,
        &name,
        at,
        Align2::LEFT_CENTER,
        Src::Key("arca.cab.response"),
    );
    let plot = RESPONSE;
    plot.grid(b, s, m, i, p.win_rule, (6.0, 15.0));
    match choice {
        0 => {
            let y = plot.at_db(0.0);
            let ends = [m.p(plot.x.0, y), m.p(plot.x.1, y)];
            b.polyline(&ends, 2.0 * m.k, with_alpha(p.cream, 0.6));
        }
        6 => {}
        _ => {
            let db = res.at(set);
            let curve = (0..Response::N).map(|n| (Response::hz(n), db[n]));
            let foot = m.p(0.0, plot.y.1).y;
            // It ends, and its fill with it, where it goes under the plot.
            plot.runs(m, curve, |run| {
                b.area(run, foot, with_alpha(p.copper, 0.22));
                b.polyline(run, 2.0 * m.k, p.cream);
            });
        }
    }
}

// ---- the list and the microphones ------------------------------------------------------

/// The cabinet's list: none, Arca's five, the loaded file (which asks for one when there is
/// none). Where it was drawn.
fn field(host: &mut dyn FxHost, ui: &mut egui::Ui, s: &Style, m: &Map, i: &Ink) -> Rect {
    let rect = m.r(924.0, 56.0, 370.0, 30.0);
    let id = ui.id().with("arca-lid-cab");
    let resp = ui.interact(rect, id, Sense::click());
    let name = frame::tr("fx.arca.cab");
    let now = (host.spec().get("cab").round().max(0.0) as usize).min(6);
    let value = words::cab_name(host.spec(), now);
    resp.widget_info(|| {
        egui::WidgetInfo::labeled(egui::WidgetType::Button, true, format!("{name}: {value}"))
    });
    let learnt = controls::stepped_offer(ui, s, host, "cab", name, &resp);
    let open_id = id.with("open");
    let mut open = ui.data(|d| d.get_temp::<bool>(open_id)).unwrap_or(false);
    if resp.clicked() || learnt {
        open = !open && !learnt;
        ui.data_mut(|d| d.insert_temp(open_id, open));
    }
    let st = KitState::of(&resp, open);
    with_brush(ui.painter(), |b| {
        let (k, p) = (m.k, &i.p);
        crate::kit::board::well(b, rect, 3.0 * k, p.field, p.key_edge, p.white, k);
        if st.hovered || st.lit {
            b.rrect(rect, 3.0 * k, Fill::Solid(with_alpha(p.w_ink, 0.06)));
        }
        let word = sans(13.0, p.w_ink);
        let at = (936.0, 76.0);
        word.put(b, s, m, at, 326.0, Align2::LEFT_CENTER, Src::Str(&value));
        let v = [m.p(1275.0, 68.5), m.p(1280.0, 73.5), m.p(1285.0, 68.5)];
        b.polyline(&v, 1.6 * k, p.w_dim);
        if st.focused {
            crate::kit::focus_ring(b, rect, 3.0 * k, s);
        }
    });
    if open {
        let items: Vec<_> = words::CABS
            .iter()
            .enumerate()
            .map(|(n, key)| frame::radio(Src::Key(key), n == now))
            .collect();
        let anchor = controls::Anchor {
            at: rect.left_bottom(),
            field: rect,
        };
        if let Some(n) = controls::list(ui, s, id, anchor, 240.0, &items) {
            if n == 6 && host.spec().ir.is_none() {
                load_file(host);
            }
            host.set("cab", n as f32, None);
        }
    }
    if resp.hovered() {
        hint::set_text(ui.ctx(), name, &value, Caps::NONE);
    }
    rect
}

/// The microphones' keys on the board.
fn mic_key(n: usize) -> (f32, f32, f32, f32) {
    (924.0 + 125.0 * n as f32, 92.0, 120.0, 30.0)
}

/// A microphone's key: its capsule drawn, its name; lit when it is the one that hears.
fn mic(b: &mut Brush, s: &Style, m: &Map, i: &Ink, n: usize, on: bool, heard: bool) {
    let (k, p) = (m.k, &i.p);
    let (x, y, w, h) = mic_key(n);
    key(b, m, i, m.r(x, y, w, h), on && heard);
    let ink = match (on, heard) {
        (true, true) => p.copper,
        (_, false) => p.w_dim,
        (false, true) => p.w_ink,
    };
    let sign = if on && heard { p.copper } else { p.w_dim };
    let (px, py) = (x + 15.0, y + 15.0);
    match n {
        0 => {
            b.circle_stroke(m.p(px, py - 2.0), 5.0 * k, 1.4 * k, sign);
            b.segment(m.p(px, py + 3.0), m.p(px, py + 8.0), 1.6 * k, sign, true);
        }
        1 => {
            b.rrect_stroke(m.r(px - 4.0, py - 8.0, 8.0, 14.0), 2.0 * k, 1.4 * k, sign);
            b.segment(m.p(px, py - 6.0), m.p(px, py + 4.0), k, sign, false);
        }
        _ => {
            b.circle_stroke(m.p(px, py - 1.0), 6.0 * k, 1.4 * k, sign);
            b.circle(m.p(px, py - 1.0), 2.0 * k, Fill::Solid(sign));
        }
    }
    let word: Words = if on && heard {
        strong(12.5, ink, 0.0)
    } else {
        sans(12.5, ink)
    };
    let at = (x + 27.0, y + 20.0);
    put(
        b,
        s,
        m,
        &word,
        at,
        Align2::LEFT_CENTER,
        Src::Key(words::MICS[n]),
    );
}

/// The cabinet's panel over its baked box: its controls, then what they say.
pub fn show(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    i: &Ink,
    res: &mut Response,
) -> Hits {
    let mut h = Hits {
        mics: std::array::from_fn(|n| {
            let (x, y, w, h) = mic_key(n);
            m.r(x, y, w, h)
        }),
        ..Hits::default()
    };
    h.field = field(host, ui, s, m, i);
    let now = (host.spec().get("mic").round().max(0.0) as usize).min(2);
    let name = frame::tr("fx.arca.mic");
    for (n, r) in h.mics.iter().enumerate() {
        let id = ui.id().with(("arca-lid-mic", n));
        let said = (frame::tr(words::MICS[n]), frame::tr("arca.cab.mic_tip"));
        choice(host, ui, s, *r, id, ("mic", name), (n, now), said);
    }
    let span = |(a, z, y): (f32, f32, f32), up: f32| m.r(a, y - up, z - a, up + 10.0);
    h.position = span(POSITION, 4.0);
    h.distance = span(DISTANCE, 8.0);
    let (chosen, _) = cab_settings(host.spec());
    h.cone = front(chosen).map(|f| (m.p(f.speakers[0].0, f.speakers[0].1), f.r * m.k));
    drag(host, ui, m, &h);

    // What the gestures did is drawn this frame.
    let (chosen, set) = cab_settings(host.spec());
    let box_ = front(chosen);
    let on = box_.is_some();
    let ctx = ui.ctx().clone();
    let (at, word) = readings(&ctx, s, m, i, &set);
    let file = host.spec().ir.as_ref().map(|f| f.name().to_string());
    let kind = (host.spec().get("mic").round().max(0.0) as usize).min(2);
    with_brush(ui.painter(), |b| {
        for n in 0..3 {
            mic(b, s, m, i, n, n == kind, on);
        }
        let name = caps(11.0, i.p.w_dim, 0.08);
        let left = Align2::LEFT_CENTER;
        put(
            b,
            s,
            m,
            &name,
            (924.0, 142.0),
            left,
            Src::Key("arca.cab.front"),
        );
        match &box_ {
            Some(f) => microphone(b, m, i, f, &set),
            None => no_box(b, s, m, i, file.as_deref(), chosen),
        }
        position(b, s, m, i, &set, on);
        side(b, s, m, i, &set, on, word);
        response(b, s, m, i, res, &set, chosen);
    });
    for (n, read) in READINGS.iter().enumerate() {
        h.readings[n] = cell(host, ui, s, m, i, read, at[n], on);
    }
    h
}

#[cfg(test)]
mod tests {
    use super::*;
    use cantus_dsp::arca::cab::Cabinet;

    /// Every cabinet under every microphone, on the cap and at the edge, near and far: its
    /// response is one curve that ends on the plot's foot, well inside the plot's right
    /// side, and never passes its top.
    #[test]
    fn every_response_ends_where_it_leaves_the_plot() {
        let body = Rect::from_min_size(Pos2::ZERO, vec2(1320.0, 678.0));
        let m = Map::window_of(body, 1320.0, 740.0);
        let (foot, right) = (m.p(0.0, RESPONSE.y.1).y, m.p(RESPONSE.x.1, 0.0).x);
        let mut res = Response::default();
        for cabinet in Cabinet::ALL {
            for mic in Mic::ALL {
                for (position, distance_cm) in [(0.0, 1.0), (0.3, 3.0), (1.0, 1.0), (1.0, 30.0)] {
                    let set = CabSettings {
                        cabinet,
                        mic,
                        position,
                        distance_cm,
                    };
                    let db = *res.at(&set);
                    let most = db.iter().fold(f32::MIN, |a, d| a.max(*d));
                    assert!(most < RESPONSE.db.0, "{set:?}: {most} dB");
                    let curve = (0..Response::N).map(|n| (Response::hz(n), db[n]));
                    let mut ends = Vec::new();
                    RESPONSE.runs(&m, curve, |run| {
                        let on_foot = |p: &&Pos2| (p.y - foot).abs() < 1e-3;
                        assert_eq!(run.iter().filter(on_foot).count(), 1, "{set:?}");
                        ends.push(run[run.len() - 1]);
                    });
                    assert_eq!(ends.len(), 1, "{set:?}");
                    let end = ends[0];
                    assert!(
                        (end.y - foot).abs() < 1e-3 && end.x < right - 10.0,
                        "{set:?}"
                    );
                }
            }
        }
    }
}
