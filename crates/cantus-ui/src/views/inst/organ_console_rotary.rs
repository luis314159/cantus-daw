//! The console's rotary speaker (`organ_console`): the cabinet from the front on the printed
//! chart — the horn on top and the drum below at the angles the engine reports, each
//! foreshortened as it turns — with each rotor's speed now and where it is heading, over
//! Stop · Slow · Fast.
//!
//! The view is the listener's: angle 0 points at them (`organum::rotary`), and what the
//! model has on its left (+y, the left microphone's side) is on the picture's left.

use super::{mono, nb, parts, sans, Hits, Kit, Turning, ROTARY};
use crate::app::CantusApp;
use crate::i18n::tf;
use crate::kit::color::with_alpha;
use crate::kit::hint::{self, Caps};
use crate::kit::text::Src;
use crate::kit::{with_brush, Brush, Fill};
use cantus_dsp::organum::OrganSettings;
use egui::{pos2, vec2, Align2, Color32, Pos2, Sense};
use std::f32::consts::TAU;

/// The chart, and the cabinet on it: its middle, half its width, its top, the shelf between
/// the rotors, its foot. Over it the paper keeps a line of its own, for what the card says
/// when the speaker is off the output.
const PAPER: (f32, f32, f32, f32) = (ROTARY.0 + 10.0, ROTARY.1 + 32.0, 288.0, 218.0);
const CX: f32 = PAPER.0 + PAPER.2 * 0.36;
const HALF: f32 = PAPER.2 * 0.28;
const CAB_TOP: f32 = PAPER.1 + 20.0;
const CAB_BOT: f32 = PAPER.1 + PAPER.3 - 11.0;
const SHELF: f32 = CAB_TOP + (CAB_BOT - CAB_TOP) * 0.48;
/// The horn's axle, its arm's length and its bell's mouth.
const HORN_Y: f32 = CAB_TOP + (SHELF - CAB_TOP) * 0.58;
const ARM: f32 = HALF * 0.80;
const MOUTH: f32 = 11.0;
/// The drum: its top and foot, its half width, its rim's half depth.
const DRUM: (f32, f32) = (SHELF + 18.0, CAB_BOT - 22.0);
const DRUM_R: f32 = HALF * 0.72;
const DRUM_RY: f32 = 6.0;
/// The speeds' column.
const SPEEDS_X: f32 = CX + HALF + 26.0;

const SPEEDS: [&str; 3] = ["organ.speed_stop", "organ.speed_slow", "organ.speed_fast"];

pub(super) fn card(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    c: &Kit<'_>,
    hits: &mut Hits,
    o: &OrganSettings,
    turn: &Turning,
) {
    let (x, y, w, h) = ROTARY;
    with_brush(ui.painter(), |b| {
        parts::title(
            b,
            c,
            (x + 12.0, y + 20.0),
            Src::Key("organ.rotary"),
            w - 24.0,
            Some(o.rotary_on),
        );
        parts::paper(b, c, PAPER, 12.0);
    });
    pilot(
        app,
        ui,
        c,
        hits,
        "rot.out",
        o.rotary_on,
        0.0,
        (x + 18.0, y + 16.0),
    );
    let mics = handles(app, ui, c, hits, o);
    with_brush(ui.painter(), |b| {
        cabinet(b, c, turn, o.rotary_on, mics);
        speeds(b, c, hits, o, turn);
        if !o.rotary_on {
            let words = sans(11.0, c.p.amber_p, true);
            let src = Src::Key("organ.rotary_bypassed");
            let words = c.fitted(b.ctx(), words, src, PAPER.2 - 14.0);
            let at = (PAPER.0 + 8.0, PAPER.1 + 11.5);
            c.put(b, words, at, Align2::LEFT_CENTER, src);
        }
    });
    let tw = (w - 36.0) / 3.0;
    let at = |i: usize| (x + 10.0 + i as f32 * (tw + 8.0), y + h - 42.0, tw, 30.0);
    parts::tabs(
        app,
        ui,
        c,
        hits,
        "rot.speed",
        &SPEEDS,
        &[at(0), at(1), at(2)],
        12.5,
        "face.organum.speed_tip",
    );
}

/// A card's pilot lamp at `(cx, cy)`, lit while `on`: a click flips the parameter, lit at
/// `lit_value`, learnt the lamp's way.
#[allow(clippy::too_many_arguments)]
pub(super) fn pilot(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    c: &Kit<'_>,
    hits: &mut Hits,
    key: &'static str,
    on: bool,
    lit_value: f32,
    (cx, cy): (f32, f32),
) {
    let r = c.m.r(cx - 10.0, cy - 10.0, 20.0, 20.0);
    super::super::power_at(app, ui, r, c.track, key, on, lit_value);
    hits.note(key, r);
}

/// What the cabinet's picture lets a hand move, as the classic's from above: the microphones
/// (across for the angle between them, up and down for how far they stand) and the horn
/// (across for where the brake parks it). Which of the microphones is under the pointer.
fn handles(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    c: &Kit<'_>,
    hits: &mut Hits,
    o: &OrganSettings,
) -> [bool; 2] {
    let r = &o.rotary;
    let k = c.m.k;
    let area =
        c.m.r(CX - HALF + 6.0, HORN_Y - 20.0, 2.0 * HALF - 12.0, 40.0);
    let id = egui::Id::new(("organ-console-brake", c.track.0));
    let resp = ui.interact(area, id, Sense::click_and_drag());
    let turns = resp.drag_delta().x / k;
    if resp.dragged() && turns != 0.0 {
        // The cabinet's width is a whole turn; to the right the horn turns to the right.
        let deg = (r.brake_deg - turns * 360.0 / (2.0 * HALF)).rem_euclid(360.0);
        super::super::set(app, c.track, "rot.brake", deg.min(359.0), true);
    }
    if resp.double_clicked() {
        let park = c.spec.kind.param("rot.brake").map_or(0.0, |i| i.default);
        super::super::set(app, c.track, "rot.brake", park, true);
    }
    if resp.drag_stopped() || resp.double_clicked() {
        app.end_gesture();
    }
    if resp.hovered() || resp.dragged() {
        let deg = format!("{:.0}", r.brake_deg);
        let tip = tf("face.organum.brake_tip", &[("deg", &deg)]);
        hint::set_text(ui.ctx(), &tip, "", Caps::PARAM);
    }
    hits.note("handle.brake", area);
    let mut hot = [false; 2];
    for (i, side) in [-1.0f32, 1.0].into_iter().enumerate() {
        let mx = CX + side * (HALF + 11.0);
        let area = c.m.r(mx - 9.0, HORN_Y - 9.0, 18.0, 30.0);
        let id = egui::Id::new(("organ-console-mic", c.track.0, i));
        let resp = ui.interact(area, id, Sense::click_and_drag());
        let d = resp.drag_delta() / k;
        if resp.dragged() && d != egui::Vec2::ZERO {
            let dist = (r.mic_distance_cm + d.y).clamp(10.0, 200.0);
            let spread = (r.mic_spread_deg + d.x * side).clamp(0.0, 180.0);
            let spread = ("rot.spread", spread);
            super::super::set_two(app, c.track, ("rot.dist", dist), spread);
        }
        if resp.double_clicked() {
            let def = |key: &str| c.spec.kind.param(key).map_or(0.0, |i| i.default);
            let dist = ("rot.dist", def("rot.dist"));
            super::super::set_two(app, c.track, dist, ("rot.spread", def("rot.spread")));
        }
        if resp.drag_stopped() || resp.double_clicked() {
            app.end_gesture();
        }
        hot[i] = resp.hovered() || resp.dragged();
        if hot[i] {
            let tip = tf(
                "organ.mic_tip",
                &[
                    ("cm", &format!("{:.0}", r.mic_distance_cm)),
                    ("deg", &format!("{:.0}", r.mic_spread_deg)),
                ],
            );
            hint::set_text(ui.ctx(), &tip, "", Caps::PARAM);
        }
        hits.note(
            if i == 0 {
                "handle.mic_l"
            } else {
                "handle.mic_r"
            },
            area,
        );
    }
    hot
}

/// An ellipse's points round `o` (screen), half as wide as `rx`, half as tall as `ry`.
fn ellipse(o: Pos2, rx: f32, ry: f32) -> [Pos2; 33] {
    let mut pts = [Pos2::ZERO; 33];
    for (i, q) in pts.iter_mut().enumerate() {
        let a = TAU * i as f32 / 32.0;
        *q = o + vec2(rx * a.cos(), ry * a.sin());
    }
    pts
}

/// The cabinet, its two rotors where they are, the microphones before it.
fn cabinet(b: &mut Brush, c: &Kit<'_>, turn: &Turning, on: bool, mics: [bool; 2]) {
    let p = &c.p;
    let k = c.m.k;
    let ink = if on { p.pink } else { p.pdim };
    let frame = (CX - HALF, CAB_TOP, 2.0 * HALF, CAB_BOT - CAB_TOP);
    c.outline(b, frame, 4.0, 1.6, ink);
    for i in 0..6 {
        let y = CAB_TOP + 14.0 + i as f32 * 7.0;
        c.line(b, (CX - HALF + 10.0, y), (CX - HALF + 26.0, y), 1.2, p.pdim);
        c.line(b, (CX + HALF - 26.0, y), (CX + HALF - 10.0, y), 1.2, p.pdim);
    }
    c.line(b, (CX - HALF, SHELF), (CX + HALF, SHELF), 1.2, ink);
    for (i, side) in [-1.0f32, 1.0].into_iter().enumerate() {
        let mx = CX + side * (HALF + 11.0);
        let lead = [c.m.p(mx, HORN_Y), c.m.p(CX + side * (HALF - 30.0), HORN_Y)];
        b.dashed(&lead, 0.9 * k, p.pdim, 3.0 * k, 3.0 * k);
        let o = c.m.p(mx, HORN_Y);
        b.circle(o, if mics[i] { 5.4 } else { 4.2 } * k, Fill::Solid(p.pink));
        if mics[i] {
            b.circle_stroke(o, 7.4 * k, 1.4 * k, p.amber_p);
        }
        let side = if i == 0 {
            crate::i18n::side_left()
        } else {
            crate::i18n::side_right()
        };
        c.put(
            b,
            sans(11.0, p.pink, true),
            (mx, HORN_Y + 17.0),
            Align2::CENTER_CENTER,
            Src::Str(side),
        );
    }
    horn(b, c, turn.horn * TAU, ink);
    drum(b, c, turn.drum * TAU, ink);
}

/// The horn: its speaking bell one way and the short dummy the other, at angle `a` from the
/// listener. Across the picture each goes as the angle's sine; the bell's mouth opens as it
/// comes round to us, and shows its back when it points away.
fn horn(b: &mut Brush, c: &Kit<'_>, a: f32, ink: Color32) {
    let p = &c.p;
    let k = c.m.k;
    let (across, toward) = (-a.sin(), a.cos());
    let ex = CX + ARM * across;
    let dx = CX - ARM * 0.55 * across;
    let hub = c.m.p(CX, HORN_Y);
    c.line(b, (CX, HORN_Y + 5.0), (CX, SHELF), 1.4, p.pdim);
    let dummy = |b: &mut Brush| {
        c.line(b, (CX, HORN_Y), (dx, HORN_Y), 4.0, ink);
        b.circle(c.m.p(dx, HORN_Y), 5.0 * k, Fill::Solid(ink));
    };
    let bell = |b: &mut Brush| {
        let o = c.m.p(ex, HORN_Y);
        let rim = ellipse(o, (3.0 + (MOUTH - 3.0) * toward.abs()) * k, MOUTH * k);
        // From the hub's edge: over the axle's ring it blotted it.
        let neck = 5.5 * k * (o.x - hub.x).signum();
        let throat = [
            hub + vec2(neck, -3.0 * k),
            pos2(o.x, o.y - MOUTH * k),
            pos2(o.x, o.y + MOUTH * k),
            hub + vec2(neck, 3.0 * k),
        ];
        if (o.x - hub.x).abs() > 6.0 * k {
            b.polygon(&throat, with_alpha(ink, 0.85));
        }
        b.polygon(&rim[..32], if toward >= 0.0 { p.paper2 } else { ink });
        b.polyline(&rim, 1.6 * k, ink);
    };
    let axle = |b: &mut Brush| {
        b.circle(hub, 5.0 * k, Fill::Solid(p.paper));
        b.circle_stroke(hub, 5.0 * k, 1.8 * k, ink);
    };
    // What is nearer the listener is drawn over what is behind it.
    if toward >= 0.0 {
        dummy(b);
        axle(b);
        bell(b);
    } else {
        bell(b);
        axle(b);
        dummy(b);
    }
}

/// The drum: a cylinder, its scoop's window at angle `a` from the listener — filled while it
/// faces us, an outline through the wall while it faces away.
fn drum(b: &mut Brush, c: &Kit<'_>, a: f32, ink: Color32) {
    let p = &c.p;
    let k = c.m.k;
    let (y0, y1) = DRUM;
    let (rx, ry) = (DRUM_R * k, DRUM_RY * k);
    let top = ellipse(c.m.p(CX, y0), rx, ry);
    let foot = ellipse(c.m.p(CX, y1), rx, ry);
    // The wall: the foot's front half, up to the top's rim.
    let mut wall = [Pos2::ZERO; 19];
    wall[..17].copy_from_slice(&foot[..17]);
    wall[17] = c.m.p(CX - DRUM_R, y0);
    wall[18] = c.m.p(CX + DRUM_R, y0);
    b.polygon(&wall, p.paper2);
    let mut edge = [Pos2::ZERO; 19];
    edge[0] = wall[18];
    edge[1..18].copy_from_slice(&foot[..17]);
    edge[18] = wall[17];
    b.polyline(&edge, 1.5 * k, ink);
    let (across, toward) = (-a.sin(), a.cos());
    let sx = CX + DRUM_R * across;
    let ww = (22.0 * toward.abs()).max(3.0);
    let r = (sx - ww * 0.5, y0 + 7.0, ww, y1 - y0 - 10.0);
    if toward > 0.0 {
        c.rect(b, r, 2.0, Fill::Solid(with_alpha(ink, 0.75)));
    }
    let line = with_alpha(ink, if toward > 0.0 { 0.75 } else { 0.5 });
    c.outline(b, r, 2.0, 1.2, line);
    b.polygon(&top[..32], p.paper);
    b.polyline(&top, 1.5 * k, ink);
    c.line(b, (CX, y1 + DRUM_RY), (CX, CAB_BOT - 4.0), 1.4, p.pdim);
}

/// Each rotor's speed now and where it is heading, and how far of its fast speed it is.
fn speeds(b: &mut Brush, c: &Kit<'_>, hits: &mut Hits, o: &OrganSettings, t: &Turning) {
    let p = &c.p;
    let r = &o.rotary;
    let rows = [
        ("organ.horn", t.horn_rpm, t.horn_to, r.horn_fast_rpm, HORN_Y),
        (
            "organ.drum",
            t.drum_rpm,
            t.drum_to,
            r.drum_fast_rpm,
            (DRUM.0 + DRUM.1) * 0.5 - 4.0,
        ),
    ];
    let x = SPEEDS_X;
    let bw = PAPER.0 + PAPER.2 - 8.0 - x;
    for (name, now, to, fast, y) in rows {
        let at = |dy: f32| (x, y + dy);
        let left = Align2::LEFT_CENTER;
        c.put(b, sans(11.5, p.pink, true), at(-12.0), left, Src::Key(name));
        let says = format!("{now:.0} rpm");
        c.put(
            b,
            mono(12.0, p.pink, true),
            at(4.0),
            left,
            Src::Str(&nb(&says)),
        );
        let heads = format!("\u{2192} {to:.0}");
        c.put(
            b,
            mono(11.5, p.pdim, false),
            at(19.0),
            left,
            Src::Str(&nb(&heads)),
        );
        hits.read(name, format!("{says} {heads}"));
        let share = |v: f32| (v / fast.max(1.0)).clamp(0.0, 1.0) * bw;
        c.rect(b, (x, y + 25.0, bw, 4.0), 2.0, Fill::Solid(p.pgrid));
        let done = share(now);
        if done > 0.5 {
            c.rect(
                b,
                (x, y + 25.0, done, 4.0),
                2.0_f32.min(done * 0.5),
                Fill::Solid(p.amber_p),
            );
        }
        if to > 0.0 && to < fast - 0.5 {
            // Where it is heading, short of fast.
            let tx = x + share(to);
            c.line(b, (tx, y + 23.0), (tx, y + 31.0), 1.4, p.pink);
        }
    }
}
