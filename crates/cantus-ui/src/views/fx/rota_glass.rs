//! Rota's three glasses on the «Media luna» face (round 51, ADR 0190's way; the approved
//! board `docs/round51/faces4/rota-A.png`): the two **rev counters** (each rotor's speed now
//! between the slow and fast marks its knobs set), the cabinet **from above** (the horn and
//! the drum at the angles the engine reports, each with the arc it swept in the last tenth
//! of a second, the two microphones as handles on the distance rings) and **the ramps**
//! (speed against time since the switch, the DSP's own law, a dot where each rotor is).
//!
//! Every needle, trail and dot is the unit's telemetry (`cantus_engine::fx::rota`): the
//! angle and speed of each rotor and the switch as notes left it. The curves and the times
//! are computed from the settings as the engine computes them (`fx::rota::settings`); where
//! a rotor is on its curve is read back from its speed now through the same law.

use super::super::board::{Map, Words};
use super::super::host::FxHost;
use super::moon::{width, Face};
use crate::kit::board as part;
use crate::kit::color::{mix, with_alpha};
use crate::kit::hint::{self, Caps};
use crate::kit::skin::boards::RotaInk;
use crate::kit::skin::Weight;
use crate::kit::text::Src;
use crate::kit::{Brush, Fill, Style};
use cantus_dsp::rota::RotaSettings;
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect, Sense};
use std::f32::consts::{PI, TAU};
use std::fmt::Write as _;

/// The rev counters' centres and radius (board).
pub const TACHS: [(f32, f32); 2] = [(112.0, 368.0), (302.0, 368.0)];
pub const TACH_R: f32 = 80.0;
/// The glass from above and the ramps' glass (board: x, y, w, h).
pub const ABOVE: (f32, f32, f32, f32) = (422.0, 80.0, 432.0, 398.0);
pub const RAMPS: (f32, f32, f32, f32) = (890.0, 80.0, 342.0, 284.0);
/// The cabinet's centre from above.
const AC: (f32, f32) = (ABOVE.0 + ABOVE.2 * 0.5, ABOVE.1 + ABOVE.3 * 0.5 - 6.0);
/// The distance rings: 10 cm at `NEAR`, 300 cm at `FAR` (board points from the centre).
const NEAR: f32 = 108.0;
const FAR: f32 = 178.0;
/// The ramps' plot.
const GX0: f32 = RAMPS.0 + 44.0;
const GX1: f32 = RAMPS.0 + RAMPS.2 - 14.0;
const GY0: f32 = RAMPS.1 + 30.0;
const GY1: f32 = RAMPS.1 + RAMPS.3 - 32.0;
/// How long a trail is: where the rotor was this long ago.
pub const TRAIL_S: f32 = 0.1;

/// One rotor as the face reads it.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct Rotor {
    pub slow: f32,
    pub fast: f32,
    /// Its time constants up and down, as the ramp scales them (s).
    pub up: f32,
    pub down: f32,
    /// Its angle now (turns) and its speed now (rpm).
    pub turns: f32,
    pub rpm: f32,
    /// Its angle and speed are the engine's (none before the unit has run).
    pub heard: bool,
}

/// The way a rotor goes: from `from` toward `to` with time constant `tau`.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Way {
    pub from: f32,
    pub to: f32,
    pub tau: f32,
}

impl Way {
    /// The speed `t` seconds after the switch (the DSP's first-order lag).
    pub fn at(&self, t: f32) -> f32 {
        self.to + (self.from - self.to) * (-t / self.tau.max(1e-4)).exp()
    }

    /// How long since the switch a rotor at `rpm` is on this way; none once it has arrived
    /// (within half a revolution a minute, as Classic reads it) or when it is off the way.
    pub fn since(&self, rpm: f32) -> Option<f32> {
        if (rpm - self.to).abs() <= 0.5 || (self.from - self.to).abs() < 1e-3 {
            return None;
        }
        let q = (rpm - self.to) / (self.from - self.to);
        if q <= 0.0 {
            return None;
        }
        Some(-self.tau * q.min(1.0).ln())
    }
}

impl Rotor {
    /// The way the switch has it now (`speed`: 0 the brake, 1 slow, 2 fast), and the other
    /// way, faint: down to Slow and up to Fast; to the brake, from Fast down to a stop.
    pub fn ways(&self, speed: usize) -> (Way, Way) {
        let up = Way {
            from: self.slow,
            to: self.fast,
            tau: self.up,
        };
        let down = Way {
            from: self.fast,
            to: self.slow,
            tau: self.down,
        };
        match speed {
            2 => (up, down),
            0 => (
                Way {
                    from: self.fast,
                    to: 0.0,
                    tau: self.down,
                },
                up,
            ),
            _ => (down, up),
        }
    }

    /// The arc it swept in the last tenth of a second, radians.
    pub fn trail(&self) -> f32 {
        if !self.heard {
            return 0.0;
        }
        (self.rpm / 60.0 * TRAIL_S * TAU).clamp(0.0, TAU * 0.97)
    }
}

/// The two rotors from the settings and what was heard (`heard`: the telemetry's angle and
/// speed of each), or, before the unit has run, the switch's own speeds standing still.
pub fn rotors(
    rs: &RotaSettings,
    horn: (f32, f32),
    drum: (f32, f32),
    seen: bool,
    speed: usize,
) -> [Rotor; 2] {
    let target = |slow: f32, fast: f32| match speed {
        2 => fast,
        1 => slow,
        _ => 0.0,
    };
    [
        Rotor {
            slow: rs.horn_slow_rpm,
            fast: rs.horn_fast_rpm,
            up: rs.horn_up_s,
            down: rs.horn_down_s,
            turns: horn.0,
            rpm: if seen {
                horn.1
            } else {
                target(rs.horn_slow_rpm, rs.horn_fast_rpm)
            },
            heard: seen,
        },
        Rotor {
            slow: rs.drum_slow_rpm,
            fast: rs.drum_fast_rpm,
            up: rs.drum_up_s,
            down: rs.drum_down_s,
            turns: drum.0,
            rpm: if seen {
                drum.1
            } else {
                target(rs.drum_slow_rpm, rs.drum_fast_rpm)
            },
            heard: seen,
        },
    ]
}

/// The time since the switch the face marks «now»: the drum's while it still moves (it is
/// the slow one), else the horn's; none when both have arrived or nothing was heard.
pub fn since(r: &[Rotor; 2], speed: usize, seen: bool) -> Option<f32> {
    if !seen {
        return None;
    }
    let [h, d] = r;
    d.ways(speed)
        .0
        .since(d.rpm)
        .or_else(|| h.ways(speed).0.since(h.rpm))
}

/// Night's phosphor bloom, 0 elsewhere.
fn bloom(p: &RotaInk) -> f32 {
    (p.glow / 2.2).clamp(0.0, 1.0)
}

/// A trace on the glass, blooming in Night.
fn trace(b: &mut Brush, pts: &[Pos2], w: f32, col: Color32, p: &RotaInk, k: f32) {
    let g = bloom(p);
    if g > 0.0 {
        b.glow_polyline(pts, w, col, with_alpha(col, 0.30 * g), 4.5 * k);
    } else {
        b.polyline(pts, w, col);
    }
}

/// A glass in its case: the case's lip, the dark glass, its faint light toward the middle.
pub fn glass(b: &mut Brush, m: &Map, p: &RotaInk, (x, y, w, h): (f32, f32, f32, f32)) {
    let k = m.k;
    let case = m.r(x - 3.0, y - 3.0, w + 6.0, h + 6.0);
    b.rrect(
        case,
        8.0 * k,
        Fill::V(mix(p.case, p.white, 0.10), mix(p.case, p.black, 0.4)),
    );
    b.rrect_stroke(case, 8.0 * k, k, p.edge);
    let r = m.r(x, y, w, h);
    b.rrect(r, 6.0 * k, Fill::Solid(p.glass));
    let c = m.p(x + w * 0.5, y + h * 0.45);
    b.radial(
        r.shrink(2.0 * k),
        c,
        vec2(w * 0.75, h * 0.75) * k,
        &[(0.0, p.glass_hi), (1.0, with_alpha(p.glass_hi, 0.0))],
        16,
    );
}

/// The rev counter's place of `rpm` along its 240° arc (log 20 … 500 rpm), 0 … 1.
pub fn rpm_t(rpm: f32) -> f32 {
    ((rpm.max(20.0) / 20.0).ln() / 25f32.ln()).clamp(0.0, 1.0)
}

/// The rev counter's angle (screen radians) at `t`: from 150° (lower left) round the top
/// to 390° (lower right).
fn tach_a(t: f32) -> f32 {
    (150.0 + 240.0 * t).to_radians()
}

/// A rev counter on the phosphor glass: its case, log 20 … 500 rpm, the slow and fast marks
/// its two knobs set with the swing between them faint, the needle at the speed now, the
/// rotor's name and its speed big in the open foot.
#[allow(clippy::too_many_arguments)]
pub fn tach(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &RotaInk,
    (x, y): (f32, f32),
    rotor: &Rotor,
    name: &'static str,
    (col, hi): (Color32, Color32),
    buf: &mut String,
) {
    let k = m.k;
    let c = m.p(x, y);
    let rr = TACH_R * k;
    b.circle(
        c,
        rr + 6.0 * k,
        Fill::V(mix(p.case, p.white, 0.12), mix(p.case, p.black, 0.4)),
    );
    b.circle_stroke(c, rr + 6.0 * k - 0.5 * k, k, p.edge);
    b.circle(c, rr, Fill::Solid(p.glass));
    b.radial(
        Rect::from_center_size(c, egui::Vec2::splat(2.0 * rr)),
        c,
        egui::Vec2::splat(rr - 0.5 * k),
        &[(0.0, p.glass_hi), (1.0, with_alpha(p.glass_hi, 0.0))],
        16,
    );
    b.arc(
        c,
        rr - 12.0 * k,
        tach_a(0.0),
        tach_a(1.0),
        1.2 * k,
        p.pgrid_hi,
        false,
    );
    let num = Words::new(11.0, p.p_dim).mono_strong();
    for rpm in [20.0f32, 30.0, 50.0, 70.0, 100.0, 200.0, 300.0, 500.0] {
        let a = tach_a(rpm_t(rpm));
        let major = matches!(rpm as u32, 20 | 50 | 100 | 200 | 500);
        b.segment(
            part::at(c, rr - 12.0 * k, a),
            part::at(c, rr - if major { 22.0 } else { 18.0 } * k, a),
            if major { 1.3 } else { 0.9 } * k,
            p.p_dim,
            false,
        );
        if major {
            let l = part::at(c, rr - 33.0 * k, a);
            let (bx, by) = board_of(m, l);
            buf.clear();
            let _ = write!(buf, "{rpm:.0}");
            num.put(
                b,
                s,
                m,
                (bx, by + 4.0),
                40.0,
                Align2::CENTER_CENTER,
                Src::Str(buf),
            );
        }
    }
    // The slow and fast marks, and the swing between them.
    for v in [rotor.slow, rotor.fast] {
        let a = tach_a(rpm_t(v));
        b.polygon(
            &[
                part::at(c, rr - 4.0 * k, a),
                part::at(c, rr - 11.0 * k, a - 0.07),
                part::at(c, rr - 11.0 * k, a + 0.07),
            ],
            col,
        );
    }
    b.arc(
        c,
        rr - 7.0 * k,
        tach_a(rpm_t(rotor.slow)),
        tach_a(rpm_t(rotor.fast)),
        1.6 * k,
        with_alpha(col, 0.35),
        false,
    );
    // The needle at the speed now.
    let tip = part::at(c, rr - 10.0 * k, tach_a(rpm_t(rotor.rpm)));
    trace(b, &[c, tip], 2.6 * k, col, p, k);
    b.radial(
        Rect::from_center_size(c, egui::Vec2::splat(12.0 * k)),
        c,
        egui::Vec2::splat(6.0 * k),
        &[(0.0, hi), (0.95, col), (1.0, with_alpha(col, 0.0))],
        8,
    );
    let foot = y + TACH_R * 0.42;
    Words::new(11.5, col).strong().caps(11.5 * 0.16).put(
        b,
        s,
        m,
        (x, foot),
        TACH_R * 1.4,
        Align2::CENTER_CENTER,
        Src::Key(name),
    );
    buf.clear();
    let _ = write!(buf, "{:.0}", rotor.rpm.max(0.0));
    let big = Words::new(22.0, hi).mono_strong();
    let nw = width(b, s, m, &big, Src::Str(buf));
    big.put(
        b,
        s,
        m,
        (x - 12.0, foot + 24.0),
        nw + 20.0,
        Align2::CENTER_CENTER,
        Src::Str(buf),
    );
    Words::new(11.0, p.p_dim).weight(Weight::Medium).put(
        b,
        s,
        m,
        (x - 12.0 + nw * 0.5 + 4.0, foot + 24.0),
        40.0,
        Align2::LEFT_CENTER,
        Src::Key("rota.d.rpm"),
    );
}

/// The board's point of a screen point.
pub fn board_of(m: &Map, q: Pos2) -> (f32, f32) {
    let o = m.p(0.0, 0.0);
    ((q.x - o.x) / m.k, (q.y - o.y) / m.k)
}

/// A distance ring's radius from the cabinet's centre (board points): log 10 … 300 cm.
pub fn ring(cm: f32) -> f32 {
    NEAR + (FAR - NEAR) * ((cm.clamp(10.0, 300.0) / 10.0).ln() / 30f32.ln())
}

/// The cabinet's centre from above, on screen.
pub fn centre(m: &Map) -> Pos2 {
    m.p(AC.0, AC.1)
}

/// Where the two microphones stand (screen): either side of the front (down the glass), at
/// half the angle between them each, on the ring of their distance — right, then left.
pub fn mics(m: &Map, rs: &RotaSettings) -> [Pos2; 2] {
    let c = centre(m);
    let d = m.s(ring(rs.distance_cm));
    let a = (rs.spread_deg.clamp(0.0, 180.0) * 0.5).to_radians();
    [
        c + vec2(a.sin(), a.cos()) * d,
        c + vec2(-a.sin(), a.cos()) * d,
    ]
}

/// The screen angle of a rotor at `turns` (0 faces the front, down the glass), as the
/// model turns it (Classic's view from above).
fn screen(turns: f32) -> f32 {
    PI * 0.5 - TAU * turns
}

/// A microphone dragged round the cabinet (the angle between the two) and away from it
/// (their distance); each drag one undo step.
pub fn mic_drag(
    host: &mut dyn FxHost,
    face: &mut Face,
    ui: &mut egui::Ui,
    m: &Map,
    rs: &RotaSettings,
) {
    let k = m.k;
    let (x, y, w, h) = ABOVE;
    let r = m.r(x, y, w, h);
    let at = mics(m, rs);
    face.hits.mics = at;
    face.hits.above = r;
    let g = ui.interact(r, ui.id().with("rota-moon-above"), Sense::click_and_drag());
    let pointer = g.interact_pointer_pos().or(g.hover_pos());
    if g.drag_started() {
        face.drag = pointer.and_then(|pt| {
            (0..2)
                .map(|i| (i, at[i].distance(pt)))
                .filter(|(_, d)| *d < 18.0 * k)
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .map(|(i, _)| i)
        });
    }
    if let (Some(_), Some(pt), true) = (face.drag, pointer, g.dragged()) {
        let d = pt - centre(m);
        let spread = (2.0 * d.x.abs().atan2(d.y).to_degrees())
            .clamp(0.0, 180.0)
            .round();
        let t = ((d.length() - m.s(NEAR)) / m.s(FAR - NEAR)).clamp(0.0, 1.0);
        let cm = (10.0 * (t * 30f32.ln()).exp()).round().clamp(10.0, 300.0);
        if (spread - host.spec().get("spread")).abs() > 0.5 {
            host.set("spread", spread, Some("rota-mics"));
        }
        if (cm - host.spec().get("dist")).abs() > 0.5 {
            host.set("dist", cm, Some("rota-mics"));
        }
    }
    if g.drag_stopped() && face.drag.take().is_some() {
        host.end_gesture();
    }
    face.mic_hover = pointer
        .filter(|_| g.hovered() || face.drag.is_some())
        .and_then(|pt| (0..2).find(|&i| at[i].distance(pt) < 18.0 * k));
    if g.hovered() {
        hint::set_text(
            ui.ctx(),
            super::super::frame::tr("rota.d.above_name"),
            super::super::frame::tr("rota.d.above_tip"),
            Caps::NONE,
        );
    }
}

/// The cabinet from above: the distance rings (each named on itself, up and to the right,
/// the ring parted round its word), the cabinet with its louvred front, the drum with the
/// fan it swept and its scoop, the horn with its ghosts, the two microphones on their ring
/// with the angle between them, their two readings named, and the line that names the
/// trails.
#[allow(clippy::too_many_arguments)]
pub fn above(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &RotaInk,
    rs: &RotaSettings,
    rot: &[Rotor; 2],
    face: &mut Face,
) {
    let k = m.k;
    glass(b, m, p, ABOVE);
    let c = centre(m);
    let ring_w = Words::new(11.0, p.p_dim).mono_strong();
    let la = (-58.0f32).to_radians();
    for (cm, word) in [
        (10.0f32, "10\u{a0}cm"),
        (30.0, "30\u{a0}cm"),
        (100.0, "100\u{a0}cm"),
        (300.0, "300\u{a0}cm"),
    ] {
        let rb = ring(cm);
        let half = (width(b, s, m, &ring_w, Src::Str(word)) * 0.5 + 5.0) / rb;
        let col = if cm == 30.0 || cm == 100.0 {
            p.pgrid_hi
        } else {
            p.pgrid
        };
        b.arc(
            c,
            rb * k,
            la + half,
            la - half + TAU,
            k,
            with_alpha(col, 0.9),
            false,
        );
        let (lx, ly) = (AC.0 + rb * la.cos(), AC.1 + rb * la.sin());
        ring_w.put(
            b,
            s,
            m,
            (lx, ly + 4.0),
            60.0,
            Align2::CENTER_CENTER,
            Src::Str(word),
        );
    }
    // The cabinet: walnut seen from above, its louvred front facing down.
    let (cw, ch) = (176.0, 150.0);
    let cab = m.r(AC.0 - cw * 0.5, AC.1 - ch * 0.5, cw, ch);
    b.rrect(cab, 4.0 * k, Fill::Solid(mix(p.glass, p.lid, 0.35)));
    b.rrect_stroke(cab, 4.0 * k, 1.4 * k, p.lid_edge);
    for i in 0..9 {
        let xx = AC.0 - cw * 0.5 + 14.0 + i as f32 * (cw - 28.0) / 8.0;
        b.segment(
            m.p(xx, AC.1 + ch * 0.5 - 10.0),
            m.p(xx, AC.1 + ch * 0.5 - 3.0),
            1.4 * k,
            p.lid_edge,
            false,
        );
    }
    Words::new(11.0, p.p_dim).strong().caps(11.0 * 0.16).put(
        b,
        s,
        m,
        // A little lower than the board's 16: the horn pointing at the front reaches 9
        // points past the lid, and its bell must not cover the word.
        (AC.0, AC.1 + ch * 0.5 + 23.0),
        cw,
        Align2::CENTER_CENTER,
        Src::Key("rota.d.front"),
    );
    let [horn, drum] = rot;
    // The drum: the fan it swept in the last 0.1 s, its rim, its scoop.
    let dr = 58.0 * k;
    let a1 = screen(drum.turns);
    let sweep = drum.trail();
    if sweep > 0.01 {
        let n = ((sweep / 0.15).ceil() as usize).clamp(2, 48);
        let fan = with_alpha(p.drum, 0.22);
        let mut prev = part::at(c, dr, a1);
        for i in 1..=n {
            let q = part::at(c, dr, a1 + sweep * i as f32 / n as f32);
            b.shaded_tri([c, prev, q], [fan; 3]);
            prev = q;
        }
    }
    b.circle_stroke(c, dr, 1.8 * k, p.drum);
    let g = bloom(p);
    if g > 0.0 {
        for (w, al) in [(10.0, 0.10), (5.5, 0.18)] {
            b.arc(
                c,
                dr,
                a1 - 0.6,
                a1 + 0.6,
                w * k,
                with_alpha(p.drum, al * g),
                false,
            );
        }
    }
    b.arc(
        c,
        dr - 6.0 * k,
        a1 - 0.5,
        a1 + 0.5,
        6.0 * k,
        p.drum_hi,
        false,
    );
    // The horn: its ghosts where it was, the arm, the bell that speaks, the dummy.
    let hr = 84.0 * k;
    let a = screen(horn.turns);
    let hs = horn.trail();
    if hs > 0.01 {
        for (j, al) in [(3.0f32, 0.12f32), (2.0, 0.22), (1.0, 0.36)] {
            let ag = a + hs * j / 3.0;
            b.segment(
                part::at(c, hr, ag),
                part::at(c, -hr * 0.55, ag),
                3.0 * k,
                with_alpha(p.horn, al),
                false,
            );
        }
    }
    let (tip, back) = (part::at(c, hr, a), part::at(c, -hr * 0.55, a));
    trace(b, &[back, tip], 4.0 * k, p.horn_hi, p, k);
    let n = egui::Vec2::angled(a + PI * 0.5);
    b.polygon(
        &[
            part::at(c, hr - 26.0 * k, a),
            tip + n * 14.0 * k,
            tip - n * 14.0 * k,
        ],
        p.horn_hi,
    );
    b.polygon(
        &[
            part::at(c, -hr * 0.55 + 14.0 * k, a),
            back + n * 7.0 * k,
            back - n * 7.0 * k,
        ],
        with_alpha(p.horn, 0.8),
    );
    b.circle(c, 6.0 * k, Fill::Solid(p.glass));
    b.circle_stroke(c, 6.0 * k, 1.6 * k, p.horn_hi);
    // The microphones on their ring, the angle between them dashed along it.
    let at = mics(m, rs);
    let rm = m.s(ring(rs.distance_cm));
    let half_a = (rs.spread_deg.clamp(0.0, 180.0) * 0.5).to_radians();
    if half_a > 0.01 {
        let mut pts = [Pos2::ZERO; 33];
        for (i, q) in pts.iter_mut().enumerate() {
            let t = i as f32 / 32.0;
            *q = part::at(c, rm, PI * 0.5 - half_a + 2.0 * half_a * t);
        }
        b.dashed(&pts, 1.2 * k, with_alpha(p.p_dim, 0.8), 4.0 * k, 4.0 * k);
    }
    let letter = Words::new(11.5, p.p_ink).strong();
    for (i, q) in at.iter().enumerate() {
        b.segment(c, *q, k, with_alpha(p.p_dim, 0.45), false);
        let lit = face.drag == Some(i) || face.mic_hover == Some(i);
        b.circle(*q, 12.0 * k, Fill::Solid(p.glass));
        b.circle_stroke(
            *q,
            12.0 * k,
            if lit { 2.4 } else { 1.6 } * k,
            if lit { p.horn_hi } else { p.p_ink },
        );
        b.circle(*q, 6.5 * k, Fill::V(p.white, p.p_dim));
        let (bx, by) = board_of(m, *q);
        let (x, align, key) = if i == 0 {
            (bx + 18.0, Align2::LEFT_CENTER, "face.rota.right")
        } else {
            (bx - 18.0, Align2::RIGHT_CENTER, "face.rota.left")
        };
        letter.put(b, s, m, (x, by + 4.0), 24.0, align, Src::Key(key));
    }
    // The two readings under the front, named as Classic names them.
    let name = Words::new(11.0, p.p_dim).strong().caps(11.0 * 0.08);
    let value = Words::new(12.5, p.p_ink).mono_strong();
    let mut b1 = std::mem::take(&mut face.buf);
    let mut b2 = std::mem::take(&mut face.buf2);
    b1.clear();
    let _ = write!(b1, "{:.0}\u{b0}", rs.spread_deg);
    b2.clear();
    let _ = write!(b2, "{:.0}\u{a0}cm", rs.distance_cm);
    let parts = [("rota.d.angle", &b1), ("rota.d.distance", &b2)];
    let mut ws = [(0.0f32, 0.0f32); 2];
    for (i, (key, v)) in parts.iter().enumerate() {
        ws[i] = (
            width(b, s, m, &name, Src::Key(key)),
            width(b, s, m, &value, Src::Str(v)),
        );
    }
    let total = ws[0].0 + 6.0 + ws[0].1 + 22.0 + ws[1].0 + 6.0 + ws[1].1;
    let y = (AC.1 + ring(rs.distance_cm) + 20.0).min(ABOVE.1 + ABOVE.3 - 26.0);
    let mut x = AC.0 - total * 0.5;
    for (i, (key, v)) in parts.iter().enumerate() {
        name.put(
            b,
            s,
            m,
            (x, y),
            ws[i].0 + 4.0,
            Align2::LEFT_CENTER,
            Src::Key(key),
        );
        x += ws[i].0 + 6.0;
        value.put(
            b,
            s,
            m,
            (x, y),
            ws[i].1 + 4.0,
            Align2::LEFT_CENTER,
            Src::Str(v),
        );
        x += ws[i].1 + 22.0;
    }
    face.buf = b1;
    face.buf2 = b2;
    Words::new(11.0, p.p_dim).weight(Weight::Medium).put(
        b,
        s,
        m,
        (ABOVE.0 + 12.0, ABOVE.1 + ABOVE.3 - 12.0),
        ABOVE.2 - 24.0,
        Align2::LEFT_CENTER,
        Src::Key("face.rota.trails"),
    );
}

/// The ramps' x of `t` seconds since the switch (log 0.01 … 10 s), board.
fn tx(t: f32) -> f32 {
    GX0 + ((t.clamp(0.01, 10.0).log10() + 2.0) / 3.0) * (GX1 - GX0)
}

/// The ramps' y of `rpm` (log 25 … 500 rpm), board.
fn ry(rpm: f32) -> f32 {
    let u = (rpm.clamp(25.0, 500.0) / 25.0).ln() / 20f32.ln();
    GY1 - u * (GY1 - GY0)
}

/// Points of a way over the plot's 0.01 … 10 s, on screen, stopping where it leaves the
/// plot under 25 rpm (the brake's way); how many.
fn way_pts(m: &Map, w: &Way, pts: &mut [Pos2; 97]) -> usize {
    let mut n = 0;
    for (i, q) in pts.iter_mut().enumerate() {
        let t = 10f32.powf(-2.0 + 3.0 * i as f32 / 96.0);
        let v = w.at(t);
        if v < 25.0 {
            break;
        }
        *q = m.p(tx(t), ry(v));
        n += 1;
    }
    n
}

/// The ramps: speed against time since the switch on log scales — the way the switch has
/// it now solid, the other way dashed and faint, a legend that says which, a line at «now»
/// with a dot where each rotor is (at the end once it has arrived); under the glass the
/// four times as the ramp scales them.
#[allow(clippy::too_many_arguments)]
pub fn ramps(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &RotaInk,
    rot: &[Rotor; 2],
    speed: usize,
    now: Option<f32>,
    face: &mut Face,
) {
    let k = m.k;
    glass(b, m, p, RAMPS);
    let dim = Words::new(11.0, p.p_dim).mono_strong();
    for (rpm, word) in [
        (30.0f32, "30"),
        (50.0, "50"),
        (100.0, "100"),
        (200.0, "200"),
        (400.0, "400"),
    ] {
        let col = if rpm == 30.0 || rpm == 200.0 {
            p.pgrid
        } else {
            p.pgrid_hi
        };
        let y = m.p(0.0, ry(rpm)).y;
        b.hline(m.p(GX0, 0.0).x, m.p(GX1, 0.0).x, y, 0.8 * k, col);
        dim.put(
            b,
            s,
            m,
            (GX0 - 6.0, ry(rpm) + 4.0),
            40.0,
            Align2::RIGHT_CENTER,
            Src::Str(word),
        );
    }
    for (t, word, align) in [
        (0.01f32, "0.01", Align2::LEFT_CENTER),
        (0.1, "0.1", Align2::CENTER_CENTER),
        (1.0, "1", Align2::CENTER_CENTER),
        (10.0, "10\u{a0}s", Align2::RIGHT_CENTER),
    ] {
        let x = m.p(tx(t), 0.0).x;
        b.vline(x, m.p(0.0, GY0).y, m.p(0.0, GY1).y, 0.8 * k, p.pgrid_hi);
        dim.put(b, s, m, (tx(t), GY1 + 16.0), 50.0, align, Src::Str(word));
    }
    let sans = Words::new(11.0, p.p_dim).weight(Weight::Medium);
    sans.put(
        b,
        s,
        m,
        (GX0 - 6.0, GY0 - 12.0),
        40.0,
        Align2::RIGHT_CENTER,
        Src::Key("rota.d.rpm"),
    );
    // The legend, in the clear band above 500 rpm: solid, the way it goes now.
    let (solid, dashed) = match speed {
        2 => ("face.rota.up_fast", "face.rota.down_slow"),
        0 => ("face.rota.down_stop", "face.rota.up_fast"),
        _ => ("face.rota.down_slow", "face.rota.up_fast"),
    };
    let (lx, ly) = (GX0 + 6.0, GY0 - 10.0);
    b.segment(
        m.p(lx, ly - 4.0),
        m.p(lx + 14.0, ly - 4.0),
        2.4 * k,
        p.p_ink,
        false,
    );
    let lit = Words::new(11.0, p.p_ink).weight(Weight::Medium);
    let w1 = width(b, s, m, &lit, Src::Key(solid));
    lit.put(
        b,
        s,
        m,
        (lx + 19.0, ly),
        w1 + 4.0,
        Align2::LEFT_CENTER,
        Src::Key(solid),
    );
    let lx2 = lx + 19.0 + w1 + 12.0;
    b.dashed(
        &[m.p(lx2, ly - 4.0), m.p(lx2 + 14.0, ly - 4.0)],
        1.4 * k,
        with_alpha(p.p_ink, 0.7),
        4.0 * k,
        3.0 * k,
    );
    let w2 = width(b, s, m, &sans, Src::Key(dashed));
    sans.put(
        b,
        s,
        m,
        (lx2 + 19.0, ly),
        w2 + 4.0,
        Align2::LEFT_CENTER,
        Src::Key(dashed),
    );
    let legend_end = lx2 + 19.0 + w2;
    // The curves: the other way first, faint and dashed, then the way now.
    let mut pts = [Pos2::ZERO; 97];
    let cols = [(p.horn, p.horn_hi), (p.drum, p.drum_hi)];
    for (r, (col, _)) in rot.iter().zip(cols) {
        let n = way_pts(m, &r.ways(speed).1, &mut pts);
        b.dashed(&pts[..n], 1.4 * k, with_alpha(col, 0.55), 5.0 * k, 4.0 * k);
    }
    for (r, (col, _)) in rot.iter().zip(cols) {
        let n = way_pts(m, &r.ways(speed).0, &mut pts);
        trace(b, &pts[..n], 2.4 * k, col, p, k);
    }
    // Now: the line, its words, and each rotor's dot.
    if let Some(t) = now {
        let x = m.p(tx(t), 0.0).x;
        b.dashed(
            &[pos2(x, m.p(0.0, GY0).y), pos2(x, m.p(0.0, GY1).y)],
            k,
            with_alpha(p.p_ink, 0.6),
            2.0 * k,
            3.0 * k,
        );
        let t_word = super::super::frame::tr("face.rota.now");
        let (a, c) = t_word.split_once("{}").unwrap_or((t_word, ""));
        face.buf.clear();
        let _ = write!(face.buf, "{a}{t:.1}{c}");
        let ww = width(b, s, m, &lit, Src::Str(&face.buf));
        // Beside the line, clear of the legend, inside the glass.
        let x0 = (tx(t) + 6.0).max(legend_end + 12.0).min(GX1 - ww);
        lit.put(
            b,
            s,
            m,
            (x0, GY0 - 8.0),
            ww + 4.0,
            Align2::LEFT_CENTER,
            Src::Str(&face.buf),
        );
    }
    for (r, (col, hi)) in rot.iter().zip(cols) {
        let way = r.ways(speed).0;
        let at = match (r.heard, way.since(r.rpm)) {
            (true, Some(t)) => Some((tx(t), ry(r.rpm))),
            _ if way.to >= 25.0 => Some((GX1, ry(way.to))),
            _ => None,
        };
        if let Some((x, y)) = at {
            let q = m.p(x, y);
            b.circle(q, 5.0 * k, Fill::Solid(hi));
            b.circle_stroke(q, 5.0 * k, 1.5 * k, col);
        }
    }
}

/// The ramps' four times under the glass: Up and Down for the horn and the drum, as the
/// ramp scales them.
pub fn times(b: &mut Brush, s: &Style, m: &Map, p: &RotaInk, rot: &[Rotor; 2], buf: &mut String) {
    let head = Words::new(11.0, p.dim).strong().caps(11.0 * 0.06);
    head.put(
        b,
        s,
        m,
        (1112.0, 404.0),
        60.0,
        Align2::RIGHT_CENTER,
        Src::Key("rota.d.up"),
    );
    head.put(
        b,
        s,
        m,
        (1200.0, 404.0),
        70.0,
        Align2::RIGHT_CENTER,
        Src::Key("rota.d.down"),
    );
    let value = Words::new(12.0, p.ink).mono_strong();
    for (i, (r, key)) in rot.iter().zip(["rota.d.horn", "rota.d.drum"]).enumerate() {
        let y = 430.0 + i as f32 * 24.0;
        let col = match (i, p.light) {
            (0, false) => p.horn,
            (0, true) => p.horn_paper,
            (_, false) => p.drum,
            (_, true) => p.drum_paper,
        };
        Words::new(11.5, col).strong().caps(11.5 * 0.1).put(
            b,
            s,
            m,
            (1000.0, y),
            70.0,
            Align2::LEFT_CENTER,
            Src::Key(key),
        );
        for (x, t) in [(1112.0, r.up), (1200.0, r.down)] {
            buf.clear();
            let _ = write!(buf, "{t:.2}\u{a0}s");
            value.put(b, s, m, (x, y), 70.0, Align2::RIGHT_CENTER, Src::Str(buf));
        }
    }
}
