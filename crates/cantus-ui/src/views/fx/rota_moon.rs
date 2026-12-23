//! Rota as **«Media luna»** (round 51's fourth batch, ADR 0190's way; the approved board
//! `docs/round51/faces4/rota-A.png`): the organist's half-moon switch is the hero — a black
//! half disc on the walnut cheek, its paddle tipped to Slow, Stop or Fast, the notes' rocker
//! under it — over two rev counters, each needle at its rotor's speed now between the slow
//! and fast marks its knobs set. In the middle the cabinet from above, at the right the
//! ramps with the Ramp knob and the times; Horn, Drum, Microphones, Cabinet and Mix on the
//! deck. The glasses are `rota_glass.rs`.
//!
//! Every reading is the engine's telemetry (the rotors' angles and speeds, the switch as
//! notes left it); the face moves while it changes and rests when it holds — the brake
//! parks the rotors, a bypassed or idle unit sends nothing new — and asks for no frame then.
//! The walnut, the plates and the knobs are the unit's own in every theme
//! (`skin::boards`'s three rooms); the glasses stay dark.

use super::super::board::{self as bd, Map, Words};
use super::super::host::FxHost;
use super::super::{controls, frame, modfx};
use super::display::Reading;
use super::glass;
use crate::kit::board as part;
use crate::kit::brush::Baked;
use crate::kit::cell::CellLook;
use crate::kit::color::{mix, with_alpha};
use crate::kit::hint::{self, Caps};
use crate::kit::skin::boards::{RotaInk, RotaPal, ROTA_ROOMS};
use crate::kit::skin::Weight;
use crate::kit::text::Src;
use crate::kit::{with_brush, Brush, Fill, State, Style};
use egui::{pos2, vec2, Align2, Pos2, Rect, Sense};

/// The window the board was drawn on.
pub const WINDOW: (f32, f32) = (1260.0, 700.0);
/// The half-moon's pivot and radius (board).
const MOON: (f32, f32, f32) = (207.0, 208.0, 128.0);
/// The three places' angles round the pivot (degrees, screen): Stop up, Slow to the left,
/// Fast to the right — by the switch's value (0 stop, 1 slow, 2 fast).
const MOON_A: [f32; 3] = [-90.0, -150.0, -30.0];

/// Where each control was drawn last frame (tests point at them).
#[derive(Copy, Clone, Debug)]
pub struct Hits {
    /// The half-moon's three words: Stop, Slow, Fast.
    pub moon: [Rect; 3],
    /// The notes' rocker (Off, On) and the back's (Closed, Open).
    pub notes: [Rect; 2],
    pub open: [Rect; 2],
    /// The knobs' cells, by key.
    pub knobs: [(&'static str, Rect); 11],
    /// The microphones (right, left) and the glass they are dragged on.
    pub mics: [Pos2; 2],
    pub above: Rect,
    pub ramps: Rect,
    pub tachs: [Rect; 2],
}

impl Default for Hits {
    fn default() -> Self {
        let n = Rect::NOTHING;
        Hits {
            moon: [n; 3],
            notes: [n; 2],
            open: [n; 2],
            knobs: [("", n); 11],
            mics: [Pos2::ZERO; 2],
            above: n,
            ramps: n,
            tachs: [n; 2],
        }
    }
}

impl Hits {
    /// The cell of the knob of `key`.
    pub fn knob(&self, key: &str) -> Rect {
        self.knobs
            .iter()
            .find(|(k, _)| *k == key)
            .map_or(Rect::NOTHING, |(_, r)| *r)
    }
}

/// What the glasses show now (tests read it).
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct Now {
    /// Each rotor's angle (turns) and speed (rpm) as drawn: horn, drum.
    pub horn: (f32, f32),
    pub drum: (f32, f32),
    /// The switch as the face shows it (0 stop, 1 slow, 2 fast).
    pub speed: usize,
    /// Seconds since the switch at «now» on the ramps; none once both rotors have arrived.
    pub since: Option<f32>,
    /// The arcs swept in the last 0.1 s (degrees): horn, drum.
    pub trails: (f32, f32),
    /// Whether the readings are the engine's.
    pub heard: bool,
}

/// What the face remembers between frames.
#[derive(Debug)]
pub struct Face {
    pub hits: Hits,
    pub now: Now,
    /// The rotors as last heard: angle (turns) and speed (rpm). Before the unit has run they
    /// stand where the board drew them.
    horn: (f32, f32),
    drum: (f32, f32),
    heard_any: bool,
    /// The telemetry's angles last frame, and when they last moved: the face moves while
    /// the rotors turn in the engine; when they hold, it rests.
    heard: (f32, f32),
    moved_at: Option<f64>,
    /// A microphone being dragged (0 right, 1 left), one under the pointer.
    pub(super) drag: Option<usize>,
    pub(super) mic_hover: Option<usize>,
    /// The half-moon's place under the pointer.
    hover_moon: Option<usize>,
    /// The walnut and the plates as drawn, and what for.
    baked: Baked,
    baked_for: Option<(Rect, RotaInk)>,
    pub(super) buf: String,
    pub(super) buf2: String,
}

impl Default for Face {
    fn default() -> Self {
        Face {
            hits: Hits::default(),
            now: Now::default(),
            // The board's picture: the horn's mouth to the left, the drum's scoop up right.
            horn: (0.6806, 0.0),
            drum: (0.3472, 0.0),
            heard_any: false,
            heard: (0.0, 0.0),
            moved_at: None,
            drag: None,
            mic_hover: None,
            hover_moon: None,
            baked: Baked::default(),
            baked_for: None,
            buf: String::new(),
            buf2: String::new(),
        }
    }
}

/// How long the rotors may wait for the next block before the face rests.
const STALE_S: f64 = 0.25;

impl Face {
    /// The rotors turn in the engine, or a microphone is held: frames wanted.
    pub fn live(&self) -> bool {
        self.moved_at.is_some() || self.drag.is_some()
    }

    /// Note this frame's reading at `now` (seconds).
    fn heard(&mut self, rd: &Reading, now: f64) {
        if rd.seen {
            self.horn = rd.horn;
            self.drum = rd.drum;
            self.heard_any = true;
        }
        let at = (rd.horn.0, rd.drum.0);
        if rd.seen && at != self.heard {
            self.heard = at;
            self.moved_at = Some(now);
        } else if self.moved_at.is_some_and(|t| now - t > STALE_S || now < t) {
            self.moved_at = None;
        }
    }

    /// The readings a demo seeds (the shots): as heard.
    pub fn seed(&mut self, rd: &Reading) {
        self.heard(rd, 0.0);
        self.moved_at = None;
    }
}

/// `words`' natural width on the board, in points (its letters as [`Words::put`] sets them).
pub(super) fn width(b: &Brush, s: &Style, m: &Map, words: &Words, src: Src<'_>) -> f32 {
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

/// The plates (board: x, y, w, h): Speed, From above, Ramps; the deck's Horn and Drum,
/// Microphones, Cabinet and Mix.
const PANELS: [(f32, f32, f32, f32); 6] = [
    (14.0, 46.0, 386.0, 444.0),
    (408.0, 46.0, 460.0, 444.0),
    (876.0, 46.0, 370.0, 444.0),
    (14.0, 498.0, 386.0, 170.0),
    (408.0, 498.0, 460.0, 170.0),
    (876.0, 498.0, 370.0, 170.0),
];

/// The sections' names (board: the tab's x, the baseline, how far its rule runs).
const TITLES: [(&str, f32, f32, f32); 8] = [
    ("rota.d.speed", 28.0, 68.0, 358.0),
    ("rota.d.above", 422.0, 68.0, 432.0),
    ("rota.d.ramps", 890.0, 68.0, 342.0),
    ("rota.card.horn", 28.0, 520.0, 168.0),
    ("rota.card.drum", 214.0, 520.0, 172.0),
    ("rota.card.mics", 422.0, 520.0, 432.0),
    ("rota.card.cabinet", 890.0, 520.0, 162.0),
    ("rota.card.mix", 1070.0, 520.0, 162.0),
];

/// Everything the face draws and reaches, in `body`.
pub(super) fn body_ui(
    host: &mut dyn FxHost,
    st: &mut super::State,
    ui: &mut egui::Ui,
    s: &Style,
    body: Rect,
    tel: &[f32; 64],
) {
    let m = Map::window_of(body, WINDOW.0, WINDOW.1);
    let rd = Reading::of(tel);
    let face = &mut st.moon;
    face.heard(&rd, ui.input(|i| i.time));
    // The unit's accent, never the theme's modulation hue (round 32), at the board's scale.
    let s = modfx::body(s).scaled(m.k);
    let p = RotaPal::pick(&ROTA_ROOMS, &crate::kit::tokens::current());
    // The switch as it is now (notes may have thrown it), or as set before the unit runs.
    let set = (host.spec().get("speed").round().max(0.0) as usize).min(2);
    let shown = if rd.seen { rd.speed } else { set };
    // The walnut and the plates under everything.
    with_brush(&ui.painter_at(body), |b| {
        let key = (body, p);
        if face.baked_for != Some(key) || !b.replay(&face.baked) {
            face.baked = b.record(|b| ground(b, &m, &p));
            face.baked_for = Some(key);
        }
        for (key, x, y, w) in TITLES {
            // The brake's lamp sits over the cheek's rule: the rule parts round it.
            let gap =
                (key == "rota.d.speed" && shown == 0).then_some((MOON.0 - 14.0, MOON.0 + 14.0));
            title(b, &s, &m, &p, (x, y, w), key, gap);
        }
    });
    // The controls that change the settings first, so this frame draws what they set.
    moon(host, ui, &s, &m, &p, shown, face);
    let rocks = [
        (
            (157.0, 246.0, 100.0, 24.0),
            "notes",
            ["fx.rota.notes.0", "fx.rota.notes.1"],
            "face.rota.notes_tip",
        ),
        (
            (890.0, 564.0, 100.0, 26.0),
            "open",
            ["fx.rota.open.0", "fx.rota.open.1"],
            "face.rota.back_tip",
        ),
    ];
    for (i, (r, key, words, tip)) in rocks.into_iter().enumerate() {
        let hits = rocker(host, ui, &s, &m, &p, r, key, words, tip);
        if i == 0 {
            face.hits.notes = hits;
        } else {
            face.hits.open = hits;
        }
    }
    let (rs, _) = cantus_engine::fx::rota::settings(host.spec());
    glass::mic_drag(host, face, ui, &m, &rs);
    let (rs, _) = cantus_engine::fx::rota::settings(host.spec());
    let rot = glass::rotors(&rs, face.horn, face.drum, face.heard_any, shown);
    let since = glass::since(&rot, shown, face.heard_any);
    face.now = Now {
        horn: (rot[0].turns, rot[0].rpm),
        drum: (rot[1].turns, rot[1].rpm),
        speed: shown,
        since,
        trails: (rot[0].trail().to_degrees(), rot[1].trail().to_degrees()),
        heard: face.heard_any,
    };
    let (ax, ay, aw, ah) = glass::ABOVE;
    st.display = Some(m.r(ax, ay, aw, ah));
    let face = &mut st.moon;
    let (rx, ry, rw, rh) = glass::RAMPS;
    face.hits.ramps = m.r(rx, ry, rw, rh);
    for (i, (x, y)) in glass::TACHS.into_iter().enumerate() {
        let r = glass::TACH_R + 6.0;
        face.hits.tachs[i] = m.r(x - r, y - r, 2.0 * r, 2.0 * r);
    }
    with_brush(&ui.painter_at(body), |b| {
        moon_paint(b, &s, &m, &p, shown, face.now.heard, face.hover_moon);
        let caption = Words::new(11.0, p.dim).strong().caps(11.0 * 0.08);
        caption.put(
            b,
            &s,
            &m,
            (MOON.0, 240.0),
            300.0,
            Align2::CENTER_CENTER,
            Src::Key("rota.l.notes"),
        );
        caption.put(
            b,
            &s,
            &m,
            (890.0, 556.0),
            120.0,
            Align2::LEFT_CENTER,
            Src::Key("rota.l.back"),
        );
        let mut buf = std::mem::take(&mut face.buf);
        for (i, name) in ["rota.d.horn", "rota.d.drum"].into_iter().enumerate() {
            let inks = if i == 0 {
                (p.horn, p.horn_hi)
            } else {
                (p.drum, p.drum_hi)
            };
            glass::tach(
                b,
                &s,
                &m,
                &p,
                glass::TACHS[i],
                &rot[i],
                name,
                inks,
                &mut buf,
            );
        }
        glass::times(b, &s, &m, &p, &rot, &mut buf);
        face.buf = buf;
        glass::above(b, &s, &m, &p, &rs, &rot, face);
        glass::ramps(b, &s, &m, &p, &rot, shown, since, face);
    });
    knobs(host, ui, &s, &m, &p, &mut face.hits);
}

/// The walnut cabinet and its six plates with their screws: what changes only with the
/// window and the room.
fn ground(b: &mut Brush, m: &Map, p: &RotaInk) {
    let k = m.k;
    let (x, y, w, h) = (0.0, 38.0, WINDOW.0, WINDOW.1 - 62.0);
    let r = m.r(x, y, w, h);
    b.hrect(b.snap_rect(r), &[(0.0, p.wood0), (1.0, p.wood1)]);
    // The grain: long wavy lines across, each its own width, strength and wave (the
    // board's `wood`, seeded alike every frame).
    let mut seed: u32 = 4;
    let mut rnd = move || {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (seed >> 8) as f32 / 16_777_216.0
    };
    let n = (h / 7.0) as usize;
    let mut pts = [Pos2::ZERO; 127];
    for i in 0..n {
        let y0 = y + (i as f32 + rnd()) * h / n as f32;
        let (amp, per, ph) = (1.0 + 3.0 * rnd(), 90.0 + 130.0 * rnd(), 6.3 * rnd());
        let (sw, op) = (0.5 + 1.1 * rnd(), 0.15 + 0.25 * rnd());
        for (j, q) in pts.iter_mut().enumerate() {
            let xx = x + j as f32 * w / 126.0;
            *q = m.p(xx, y0 + amp * (ph + xx / per * std::f32::consts::TAU).sin());
        }
        b.polyline(&pts, sw * k, with_alpha(p.grain, op));
    }
    let light = if p.light { 0.25 } else { 0.06 };
    b.rect(
        m.r(x, y, w, h * 0.3),
        Fill::V(with_alpha(p.white, light), with_alpha(p.white, 0.0)),
    );
    for (x, y, w, h) in PANELS {
        let r = m.r(x, y, w, h);
        b.rrect(
            r.translate(vec2(0.0, 2.0 * k)),
            6.0 * k,
            Fill::Solid(with_alpha(p.black, p.shade)),
        );
        b.rrect(
            r,
            6.0 * k,
            Fill::V(mix(p.plate, p.white, 0.05), mix(p.plate, p.black, 0.08)),
        );
        b.rrect_stroke(r, 6.0 * k, k, p.edge);
        b.hline(
            m.p(x + 6.0, 0.0).x,
            m.p(x + w - 6.0, 0.0).x,
            m.p(0.0, y + 1.0).y,
            0.8 * k,
            with_alpha(p.white, if p.light { 0.5 } else { 0.10 }),
        );
        for (sx, sy) in [
            (x + 10.0, y + 10.0),
            (x + w - 10.0, y + 10.0),
            (x + 10.0, y + h - 10.0),
            (x + w - 10.0, y + h - 10.0),
        ] {
            part::screw(b, m.p(sx, sy), 3.4 * k, p.screw, p.white, p.black);
        }
    }
}

/// A section's name: a steel-blue tab, wide capitals, a printed rule to the section's end.
fn title(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &RotaInk,
    (x, y, w): (f32, f32, f32),
    key: &str,
    gap: Option<(f32, f32)>,
) {
    let k = m.k;
    b.rrect(m.r(x, y - 10.0, 3.0, 12.0), k, Fill::Solid(p.acc));
    let got = Words::new(12.0, p.label).strong().caps(12.0 * 0.14).put(
        b,
        s,
        m,
        (x + 9.0, y),
        w - 9.0,
        Align2::LEFT_CENTER,
        Src::Key(key),
    );
    let x0 = got.right() + 10.0 * k;
    let x1 = m.p(x + w, 0.0).x;
    let yy = m.p(0.0, y - 4.0).y;
    match gap {
        Some((g0, g1)) => {
            let (g0, g1) = (m.p(g0, 0.0).x, m.p(g1, 0.0).x);
            for (a, z) in [(x0, g0.min(x1)), (g1.max(x0), x1)] {
                if got.is_positive() && a < z {
                    b.hline(a, z, yy, k, p.rule);
                }
            }
        }
        None if got.is_positive() && x0 < x1 => b.hline(x0, x1, yy, k, p.rule),
        None => {}
    }
}

/// The half-moon's place at a screen point: by its angle round the pivot (Slow left, Stop
/// up, Fast right); none outside the disc and its rail.
fn moon_at(m: &Map, q: Pos2) -> Option<usize> {
    let (cx, cy, rr) = MOON;
    let d = q - m.p(cx, cy);
    if d.y > 12.0 * m.k || (d.y < 0.0 && d.length() > m.s(rr + 4.0)) || d.x.abs() > m.s(rr + 14.0) {
        return None;
    }
    if d.y >= 0.0 {
        return Some(if d.x < 0.0 { 1 } else { 2 });
    }
    let a = d.y.atan2(d.x).to_degrees();
    Some(if a < -120.0 {
        1
    } else if a > -60.0 {
        2
    } else {
        0
    })
}

/// The half-moon switch: a click on a side or the middle throws it there (one undo step),
/// its menu offers automation and MIDI learn, the hint says what it does.
fn moon(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &RotaInk,
    shown: usize,
    face: &mut Face,
) {
    let _ = p;
    let (cx, cy, rr) = MOON;
    let r = m.r(cx - rr - 14.0, cy - rr - 4.0, 2.0 * rr + 28.0, rr + 16.0);
    let resp = ui.interact(r, ui.id().with("rota-moon"), Sense::click());
    let name = frame::tr("fx.rota.speed");
    resp.widget_info(|| {
        egui::WidgetInfo::labeled(
            egui::WidgetType::RadioGroup,
            true,
            frame::tr(super::display::SPEEDS[shown]),
        )
    });
    let learnt = controls::stepped_offer(ui, s, host, "speed", name, &resp);
    let set = host.spec().get("speed").round().max(0.0) as usize;
    if resp.clicked() && !learnt {
        if let Some(i) = resp.interact_pointer_pos().and_then(|q| moon_at(m, q)) {
            if i != set {
                host.set("speed", i as f32, None);
            }
        }
    }
    face.hover_moon = resp.hover_pos().and_then(|q| moon_at(m, q));
    if let Some(i) = face.hover_moon {
        hint::set_text(
            ui.ctx(),
            frame::tr(super::display::SPEEDS[i]),
            frame::tr("rota.d.speed_tip"),
            Caps::NONE,
        );
    }
    for (i, a) in MOON_A.into_iter().enumerate() {
        let a = a.to_radians();
        let (x, y) = (cx + (rr - 40.0) * a.cos(), cy + (rr - 40.0) * a.sin());
        face.hits.moon[i] = m.r(x - 40.0, y - 14.0, 80.0, 28.0);
    }
}

/// The half-moon as drawn: the chrome rail it pivots on, the glossy black half disc with
/// its lit rim, the three words round it (the chosen one lit, the pointed one brighter),
/// the cream paddle tipped to the chosen word, and the lamp beside it.
#[allow(clippy::too_many_arguments)]
fn moon_paint(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &RotaInk,
    shown: usize,
    _heard: bool,
    hover: Option<usize>,
) {
    use std::f32::consts::PI;
    let k = m.k;
    let (cx, cy, rr) = MOON;
    let c = m.p(cx, cy);
    let big = rr * k;
    let mut pts = [Pos2::ZERO; 65];
    for (i, q) in pts.iter_mut().enumerate() {
        *q = part::at(c, big, PI + PI * i as f32 / 64.0);
    }
    // Its shadow, soft, on the cheek (the rail is drawn over it): the disc twice, offset
    // down and faint.
    for (dy, grow, al) in [(5.0, 2.0, 0.18), (3.0, 0.5, 0.30)] {
        let mut sh = pts;
        for q in sh.iter_mut() {
            *q = c + (*q - c) * ((big + grow * k) / big) + vec2(0.0, dy * k);
        }
        b.polygon(&sh, with_alpha(p.black, al));
    }
    let rail = m.r(cx - rr - 14.0, cy - 2.0, 2.0 * rr + 28.0, 14.0);
    b.rrect(
        rail,
        5.0 * k,
        Fill::Stops(&[(0.0, p.chrome0), (0.5, p.chrome1), (1.0, p.chrome2)]),
    );
    b.rrect_stroke(rail, 5.0 * k, 0.6 * k, p.black);
    // The disc: a fan shaded top to bottom, its rim feathered.
    let top = c.y - big;
    let col = |y: f32| {
        p.moon0
            .lerp_to_gamma(p.moon1, ((y - top) / big).clamp(0.0, 1.0))
    };
    for w in pts.windows(2) {
        b.shaded_tri([c, w[0], w[1]], [col(c.y), col(w[0].y), col(w[1].y)]);
        let out = (w[0] + (w[1] - w[0]) * 0.5) - c;
        b.edge(w[0], w[1], col(w[0].y), col(w[1].y), out);
    }
    b.arc(
        c,
        big - 3.0 * k,
        PI,
        2.0 * PI,
        1.2 * k,
        with_alpha(p.white, 0.18),
        false,
    );
    b.arc(
        c,
        big * 0.91,
        (-150.6f32).to_radians(),
        (-83.7f32).to_radians(),
        8.0 * k,
        with_alpha(p.white, 0.06),
        false,
    );
    // The three words.
    for (i, a) in MOON_A.into_iter().enumerate() {
        let a = a.to_radians();
        let on = i == shown;
        let (x, y) = (cx + (rr - 40.0) * a.cos(), cy + (rr - 40.0) * a.sin());
        let size = if on { 14.0 } else { 13.0 };
        let ink = if on {
            p.horn_hi
        } else if hover == Some(i) {
            p.moon_ink
        } else {
            with_alpha(p.moon_ink, 0.78)
        };
        Words::new(size, ink).strong().caps(size * 0.12).put(
            b,
            s,
            m,
            (x, y + 5.0),
            96.0,
            Align2::CENTER_CENTER,
            Src::Key(super::display::SPEEDS[i]),
        );
    }
    // The paddle, from the pivot toward the chosen word.
    let a = MOON_A[shown].to_radians();
    let tip = part::at(c, big * 0.34, a);
    b.segment(c, tip, 15.0 * k, with_alpha(p.black, 0.35), false);
    b.segment(c, tip, 12.0 * k, p.paddle1, false);
    let n = egui::Vec2::angled(a + PI * 0.5) * 5.5 * k;
    let corners = [c + n, tip + n, tip - n, c - n];
    let (x0, x1) = (c.x.min(tip.x) - 6.0 * k, c.x.max(tip.x) + 6.0 * k);
    let (y0, y1) = (c.y.min(tip.y) - 6.0 * k, c.y.max(tip.y) + 6.0 * k);
    let shade = |q: Pos2| {
        let t = 0.5 * ((q.x - x0) / (x1 - x0) + (q.y - y0) / (y1 - y0));
        p.paddle0.lerp_to_gamma(p.paddle1, t.clamp(0.0, 1.0))
    };
    let cs = corners.map(shade);
    b.shaded_tri([corners[0], corners[1], corners[2]], [cs[0], cs[1], cs[2]]);
    b.shaded_tri([corners[0], corners[2], corners[3]], [cs[0], cs[2], cs[3]]);
    b.circle(tip, 7.0 * k, Fill::V(p.paddle0, p.paddle1));
    let spot = tip + vec2(-2.0, -2.2) * k;
    b.radial(
        Rect::from_center_size(spot, vec2(8.0, 8.0) * k),
        spot,
        vec2(3.5, 3.5) * k,
        &[
            (0.0, with_alpha(p.white, 0.9)),
            (1.0, with_alpha(p.white, 0.0)),
        ],
        8,
    );
    b.circle(c, 9.0 * k, Fill::V(p.chrome0, p.chrome2));
    b.circle_stroke(c, 9.0 * k, 0.6 * k, p.black);
    // The lamp of the chosen speed, outside the rim.
    let lamp = part::at(c, big + 12.0 * k, a);
    b.radial(
        Rect::from_center_size(lamp, vec2(18.0, 18.0) * k),
        lamp,
        vec2(9.0, 9.0) * k,
        &[
            (0.0, with_alpha(p.horn, 0.55)),
            (1.0, with_alpha(p.horn, 0.0)),
        ],
        10,
    );
    b.radial(
        Rect::from_center_size(lamp, vec2(9.0, 9.0) * k),
        lamp,
        vec2(4.0, 4.0) * k,
        &[
            (0.0, p.white),
            (0.5, p.horn),
            (0.92, p.lamp_deep),
            (1.0, with_alpha(p.lamp_deep, 0.0)),
        ],
        8,
    );
}

/// One half of a stepped parameter's switch: a click sets `key` to `value` (one undo
/// step), the right button learns it, the hint says what it does.
#[allow(clippy::too_many_arguments)]
fn key_of(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    r: Rect,
    id: (&'static str, usize),
    key: &'static str,
    value: f32,
    word: &str,
    tip: &str,
) -> State {
    let on = (host.spec().get(key) - value).abs() < 0.5;
    let resp = ui.interact(r, ui.id().with(id), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, on, word));
    let st = State::of(&resp, false).lit(on);
    let name = host
        .spec()
        .kind
        .param(key)
        .map_or("", |q| frame::tr(q.label_key));
    let learnt = controls::stepped_offer(ui, s, host, key, name, &resp);
    if resp.clicked() && !on && !learnt {
        host.set(key, value, None);
    }
    if resp.hovered() {
        hint::set_text(ui.ctx(), word, tip, Caps::NONE);
    }
    st
}

/// A rocker of two halves across (`SwitchShape::Rocker`): the chosen one pressed in, its
/// word lit and underlined in the accent. Its halves' rects.
#[allow(clippy::too_many_arguments)]
fn rocker(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &RotaInk,
    (x, y, w, h): (f32, f32, f32, f32),
    key: &'static str,
    words: [&'static str; 2],
    tip: &'static str,
) -> [Rect; 2] {
    let k = m.k;
    let outer = m.r(x, y, w, h);
    let half = w * 0.5;
    let rects = [m.r(x, y, half, h), m.r(x + half, y, half, h)];
    let mut states = [State::default(); 2];
    for i in 0..2 {
        states[i] = key_of(
            host,
            ui,
            s,
            rects[i],
            ("rota-moon-rocker", if key == "notes" { i } else { 2 + i }),
            key,
            i as f32,
            frame::tr(words[i]),
            frame::tr(tip),
        );
    }
    let chosen = usize::from(host.spec().get(key) >= 0.5);
    with_brush(ui.painter(), |b| {
        b.rrect(outer, 4.0 * k, Fill::Solid(mix(p.rock, p.black, 0.35)));
        b.rrect_stroke(outer, 4.0 * k, k, p.edge);
        for i in 0..2 {
            let on = i == chosen;
            let bx = x + i as f32 * half;
            let r = m.r(bx + 2.0, y + 2.0, half - 4.0, h - 4.0);
            let fill = if on {
                Fill::V(mix(p.rock, p.black, 0.25), mix(p.rock, p.white, 0.10))
            } else if states[i].hovered {
                Fill::V(mix(p.rock, p.white, 0.20), mix(p.rock, p.black, 0.08))
            } else {
                Fill::V(mix(p.rock, p.white, 0.14), mix(p.rock, p.black, 0.15))
            };
            b.rrect(r, 3.0 * k, fill);
            if on {
                b.rrect(
                    m.r(bx + 8.0, y + h - 6.0, half - 16.0, 2.0),
                    k,
                    Fill::Solid(p.acc),
                );
            }
            let words_ink = if on { p.ink } else { p.dim };
            let face = Words::new(11.0, words_ink).weight(if on {
                Weight::SemiBold
            } else {
                Weight::Medium
            });
            face.put(
                b,
                s,
                m,
                (
                    bx + half * 0.5,
                    y + h * 0.5 + 11.0 * 0.36 - if on { 1.0 } else { 0.0 },
                ),
                half - 4.0,
                Align2::CENTER_CENTER,
                Src::Key(words[i]),
            );
            if states[i].focused {
                crate::kit::focus_ring(b, rects[i], 3.0 * k, s);
            }
        }
    });
    rects
}

/// A knob on the plates: its parameter, its name, where it stands, its printed ends.
struct Knob {
    key: &'static str,
    label: &'static str,
    cx: f32,
    top: f32,
    r: f32,
    ends: (&'static str, &'static str),
    /// Its cell's width on the board.
    width: f32,
    value: fn(Rect, &Style) -> Rect,
    pill: controls::Pill<'static>,
}

/// A cell's well: `W` wide and 21 tall, at the foot of a cell `CW` wide.
fn well<const W: u32, const CW: u32>(rect: Rect, _s: &Style) -> Rect {
    let kk = rect.width() / CW as f32;
    Rect::from_min_size(
        pos2(
            rect.center().x - W as f32 * 0.5 * kk,
            rect.bottom() - 21.0 * kk,
        ),
        vec2(W as f32, 21.0) * kk,
    )
}

const KNOBS: [Knob; 11] = [
    Knob {
        key: "hslow",
        label: "rota.l.slow",
        cx: 70.0,
        top: 532.0,
        r: 24.0,
        ends: ("20", "80"),
        width: 72.0,
        value: well::<60, 72>,
        pill: &super::rpm_pill,
    },
    Knob {
        key: "hfast",
        label: "rota.l.fast",
        cx: 154.0,
        top: 532.0,
        r: 24.0,
        ends: ("300", "500"),
        width: 72.0,
        value: well::<60, 72>,
        pill: &super::rpm_pill,
    },
    Knob {
        key: "dslow",
        label: "rota.l.slow",
        cx: 256.0,
        top: 532.0,
        r: 24.0,
        ends: ("20", "80"),
        width: 72.0,
        value: well::<60, 72>,
        pill: &super::rpm_pill,
    },
    Knob {
        key: "dfast",
        label: "rota.l.fast",
        cx: 340.0,
        top: 532.0,
        r: 24.0,
        ends: ("250", "450"),
        width: 72.0,
        value: well::<60, 72>,
        pill: &super::rpm_pill,
    },
    Knob {
        key: "spread",
        label: "rota.l.angle",
        cx: 498.0,
        top: 532.0,
        r: 28.0,
        ends: ("0\u{b0}", "180\u{b0}"),
        width: 80.0,
        value: well::<60, 80>,
        pill: &super::deg_pill,
    },
    Knob {
        key: "dist",
        label: "rota.l.distance",
        cx: 638.0,
        top: 532.0,
        r: 28.0,
        ends: ("10", "300"),
        width: 80.0,
        value: well::<60, 80>,
        pill: &super::cm_pill,
    },
    Knob {
        key: "balance",
        label: "rota.l.balance",
        cx: 778.0,
        top: 532.0,
        r: 24.0,
        ends: ("\u{2212}12", "+12"),
        width: 72.0,
        value: well::<64, 72>,
        pill: &modfx::db_pill,
    },
    Knob {
        key: "drive",
        label: "rota.l.drive",
        cx: 1030.0,
        top: 532.0,
        r: 22.0,
        ends: ("0", "100"),
        width: 68.0,
        value: well::<52, 68>,
        pill: &modfx::pct_pill,
    },
    Knob {
        key: "mix",
        label: "rota.l.mix",
        cx: 1118.0,
        top: 532.0,
        r: 26.0,
        ends: ("0", "100"),
        width: 76.0,
        value: well::<60, 76>,
        pill: &modfx::pct_pill,
    },
    Knob {
        key: "out",
        label: "rota.l.output",
        cx: 1198.0,
        top: 532.0,
        r: 22.0,
        ends: ("\u{2212}24", "+24"),
        width: 68.0,
        value: well::<60, 68>,
        pill: &modfx::db_pill,
    },
    Knob {
        key: "ramp",
        label: "rota.l.ramp",
        cx: 936.0,
        top: 376.0,
        r: 20.0,
        ends: ("0.25", "4"),
        width: 64.0,
        value: well::<58, 64>,
        pill: &super::ramp_pill,
    },
];

/// The plates' knobs, each with every gesture of the kit's cell.
fn knobs(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &RotaInk,
    hits: &mut Hits,
) {
    for (i, kn) in KNOBS.iter().enumerate() {
        let r = m.r(kn.cx - kn.width * 0.5, kn.top, kn.width, 2.0 * kn.r + 68.0);
        hits.knobs[i] = (kn.key, r);
        let paint = |b: &mut Brush, rect: Rect, s: &Style, st: State, l: &CellLook<'_>| {
            cell(b, rect, s, st, l, p, m, kn);
        };
        bd::knob(ui, s, host, kn.key, kn.pill, r, kn.value, &paint);
    }
}

/// A knob's cell as the board draws it: its name over it, the numbered dial with its
/// printed ends, its reading in a well.
#[allow(clippy::too_many_arguments)]
fn cell(
    b: &mut Brush,
    rect: Rect,
    s: &Style,
    st: State,
    l: &CellLook<'_>,
    p: &RotaInk,
    m: &Map,
    kn: &Knob,
) {
    let Some(kl) = bd::look(l) else {
        return;
    };
    let k = m.k;
    Words::new(11.0, p.label).strong().caps(11.0 * 0.08).put(
        b,
        s,
        m,
        (kn.cx, kn.top + 11.0),
        kn.width + 40.0,
        Align2::CENTER_CENTER,
        Src::Key(kn.label),
    );
    let cy = kn.top + 28.0 + kn.r;
    let c = m.p(kn.cx, cy);
    let r = kn.r * k;
    dial(b, s, m, p, c, r, kl.value, kl.default, kn.ends);
    if st.hovered || st.active {
        b.circle_stroke(c, r + 0.5 * k, k, with_alpha(p.acc, 0.55));
    }
    let wr = (kn.value)(rect, s);
    b.rrect(wr, 3.0 * k, Fill::Solid(p.well));
    b.rrect_stroke(wr.shrink(0.5 * k), 3.0 * k, k, with_alpha(p.well_edge, 0.6));
    b.hline(
        wr.left() + 3.0 * k,
        wr.right() - 3.0 * k,
        wr.bottom() - 0.4 * k,
        0.8 * k,
        with_alpha(p.white, 0.10),
    );
    readout(b, s, m, p, wr, l.value);
    bd::marks(b, c, r + 13.0 * k, s, st, l);
}

/// A reading in its well: the number in the mono's medium, its unit after it in the sans,
/// dim, the pair centred; a word alone centred.
fn readout(b: &mut Brush, s: &Style, m: &Map, p: &RotaInk, wr: Rect, text: &str) {
    let (num, unit) = bd::split(text);
    let value = Words::new(12.5, p.ink).mono_strong();
    if unit.is_empty() {
        value.put_in(b, s, m.tk, wr, egui::Align::Center, Src::Str(num));
        return;
    }
    let unit_w = Words::new(11.0, p.dim).weight(Weight::Medium);
    let vw = width(b, s, m, &value, Src::Str(num)) * m.k;
    let uw = width(b, s, m, &unit_w, Src::Str(unit)) * m.k;
    let x0 = wr.center().x - (vw + 3.0 * m.k + uw) * 0.5;
    let left = Rect::from_min_max(
        pos2(x0 - 2.0 * m.k, wr.top()),
        pos2(x0 + vw + 2.0 * m.k, wr.bottom()),
    );
    value.put_in(b, s, m.tk, left, egui::Align::Center, Src::Str(num));
    let right = Rect::from_min_max(
        pos2(x0 + vw + 3.0 * m.k, wr.top()),
        pos2(x0 + vw + 3.0 * m.k + uw + 4.0 * m.k, wr.bottom()),
    );
    unit_w.put_in(b, s, m.tk, right, egui::Align::Min, Src::Str(unit));
}

/// A numbered dial knob (`KnobShape::Dial`, the organ's): eleven printed marks with its
/// range's two ends in words, the value's arc in steel blue from the default, a bakelite
/// body with a lit rim and a cream line, the kit's notch at a default that is not an end.
#[allow(clippy::too_many_arguments)]
fn dial(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &RotaInk,
    c: Pos2,
    r: f32,
    v: f32,
    d: f32,
    ends: (&str, &str),
) {
    let k = m.k;
    for i in 0..11 {
        let a = part::ang(i as f32 / 10.0);
        let major = i % 5 == 0;
        b.segment(
            part::at(c, r + 4.0 * k, a),
            part::at(c, r + if major { 8.0 } else { 6.5 } * k, a),
            if major { 1.2 } else { 0.9 } * k,
            p.scale,
            false,
        );
    }
    let word = Words::new(11.0, p.scale).weight(Weight::Medium);
    for (t, text) in [(0.0f32, ends.0), (1.0, ends.1)] {
        let hw = width(b, s, m, &word, Src::Str(text)) * 0.5;
        let q = part::at(c, r + (10.0 + hw * 0.75) * k, part::ang(t));
        let (bx, by) = glass::board_of(m, q);
        word.put(
            b,
            s,
            m,
            (bx, by + 12.0),
            2.0 * hw + 8.0,
            Align2::CENTER_CENTER,
            Src::Str(text),
        );
    }
    if (v - d).abs() > 1e-3 {
        b.arc(
            c,
            r + 2.0 * k,
            part::ang(v.min(d)),
            part::ang(v.max(d)),
            2.6 * k,
            p.acc,
            true,
        );
    }
    part::round_shadow(b, c + vec2(0.0, k), r, 2.5 * k, p.black, 0.55);
    b.circle(
        c,
        r,
        Fill::Stops(&[
            (0.0, mix(p.body, p.white, 0.2)),
            (0.6, p.body),
            (1.0, mix(p.body, p.black, 0.3)),
        ]),
    );
    b.circle_stroke(c, r - 0.7 * k, 1.4 * k, p.rim);
    b.circle_stroke(c, r * 0.62, k, with_alpha(p.black, 0.35));
    let a = part::ang(v);
    b.segment(
        part::at(c, r * 0.25, a),
        part::at(c, r - 3.0 * k, a),
        (r * 0.09).max(2.0 * k),
        p.pointer,
        false,
    );
    if d > 0.01 && d < 0.99 {
        let ad = part::ang(d);
        b.segment(
            part::at(c, r + 0.5 * k, ad),
            part::at(c, r + 5.0 * k, ad),
            1.8 * k,
            p.ink,
            false,
        );
    }
}
