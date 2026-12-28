//! The tape echo's keys and rockers (round 51): the clock with the song's tempo over it, the
//! feel on three keys that draw the note and say the time each makes, and the sides, each with
//! a picture of where its repeats go.

use super::super::super::board::{Map, Words};
use super::super::super::controls;
use super::super::super::frame;
use super::super::super::host::FxHost;
use super::super::{nearest_note, set_sync, synced_ms};
use super::handles::nearest_base;
use super::note::note;
use super::{screen, write_time, Hits};
use crate::kit::color::{contrast, mix, with_alpha};
use crate::kit::hint::{self, Caps};
use crate::kit::skin::boards::DelayInk;
use crate::kit::skin::Weight;
use crate::kit::text::Src;
use crate::kit::{focus_ring, with_brush, Brush, Fill, State, Style};
use cantus_dsp::delay::sync;
use egui::{Align2, Color32, Rect, Sense};
use std::fmt::Write as _;

/// A place on the board: x, y, width, height.
type Place = (f32, f32, f32, f32);

/// The clock's rocker, the feel's three keys (the first one), the sides' rocker.
const CLOCK: Place = (232.0, 430.0, 192.0, 32.0);
const FEEL: Place = (232.0, 496.0, 60.0, 95.0);
const FEEL_STEP: f32 = 66.0;
const SIDES: Place = (884.0, 430.0, 84.0, 161.0);

/// A rocker's body and its paddle over the chosen half, its top edge lit: hardware, dark in
/// every theme.
fn rocker(b: &mut Brush, m: &Map, p: &DelayInk, body: Place, paddle: Place, radius: f32) {
    let k = m.k;
    let r = m.r(body.0, body.1, body.2, body.3);
    b.rrect(r, m.s(radius), Fill::Solid(p.rock));
    b.rrect_stroke(r, m.s(radius), k, p.plate_edge);
    let r = m.r(paddle.0, paddle.1, paddle.2, paddle.3);
    let metal = [(0.0, p.paddle0), (0.5, p.paddle1), (1.0, p.paddle2)];
    b.rrect(r, m.s(3.0), Fill::Stops(&metal));
    let (x0, x1) = (r.left() + m.s(3.0), r.right() - m.s(3.0));
    let lit = with_alpha(p.white, 0.28);
    b.hline(x0, x1, r.top() + k, k, lit);
}

/// The ink of a rocker's half: lit under the paddle, between the two under the hand.
fn half_ink(p: &DelayInk, on: bool, st: State) -> Color32 {
    if on {
        p.rock_lit
    } else if st.hovered {
        mix(p.rock_dim, p.rock_lit, 0.5)
    } else {
        p.rock_dim
    }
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
    tip: &str,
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
        hint::set_text(ui.ctx(), word, tip, Caps::NONE);
    }
    (resp.clicked() && !learnt, st)
}

/// The clock on a rocker, Free and Sync side by side, the song's tempo at its caption's end.
/// Switching keeps what is heard (`set_sync`): on, the nearest note value; off, its time.
#[allow(clippy::too_many_arguments)]
pub(super) fn clock(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &DelayInk,
    hits: &mut Hits,
    bpm: f64,
    buf: &mut String,
) {
    let (x, y, w, h) = CLOCK;
    let half = w * 0.5;
    let on = usize::from(host.spec().get("sync") >= 0.5);
    let paddle = x + [3.0, half + 1.0][on];
    with_brush(ui.painter(), |b| {
        buf.clear();
        let _ = write!(buf, "{}\u{a0}BPM", screen::tempo_word(bpm));
        let tempo = Words::new(11.0, p.dim).mono_strong();
        let (right, end) = (x + w, Align2::RIGHT_CENTER);
        tempo.put(b, s, m, (right, y - 9.0), 90.0, end, Src::Str(buf));
        let paddle = (paddle, y + 3.0, half - 4.0, h - 6.0);
        rocker(b, m, p, CLOCK, paddle, 4.0);
    });
    let tip = frame::tr("delay.tempo.sync_tip");
    for (i, key) in ["face.delay.free", "face.delay.sync"]
        .into_iter()
        .enumerate()
    {
        let left = x + half * i as f32;
        let r = m.r(left, y, half, h);
        hits.clock[i] = r;
        let (id, word) = (("delay-clock", i), frame::tr(key));
        let (clicked, st) = press(host, ui, s, r, id, "sync", word, i == on, tip);
        with_brush(ui.painter(), |b| {
            let ink = half_ink(p, i == on, st);
            let t = Words::new(11.5, ink).strong().caps(0.69);
            let at = (left + half * 0.5, y + 20.0);
            t.put(
                b,
                s,
                m,
                at,
                half - 6.0,
                Align2::CENTER_CENTER,
                Src::Key(key),
            );
            if st.focused {
                focus_ring(b, r, m.s(3.0), s);
            }
        });
        if clicked && i != on {
            set_sync(host, i == 1, bpm);
        }
    }
}

/// The feel keys' ink with the clock free: as low as a word still to be read may go.
fn idle_ink(p: &DelayInk) -> Color32 {
    let ground = mix(p.plate, p.white, 0.05);
    (0..=40)
        .map(|i| mix(p.plate, p.label, i as f32 / 40.0))
        .find(|c| contrast(*c, ground) >= 4.6)
        .unwrap_or(p.label)
}

/// The feel of the note value on three keys — straight, dotted, triplet — each the note as
/// written, its word and the time it makes. With the free clock they lie flat on the plate, no
/// fill and no edge, only the feel Sync would come back to in a thin outline; a press turns the
/// song's clock on at the note each one shows: the nearest to the time with that feel.
#[allow(clippy::too_many_arguments)]
pub(super) fn feel(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &DelayInk,
    hits: &mut Hits,
    bpm: f64,
    buf: &mut String,
) {
    let spec = host.spec();
    let synced = spec.get("sync") >= 0.5;
    let set = sync::note_index(spec.get("note"));
    let time_ms = spec.get("time_ms");
    let chosen = if synced {
        set % 3
    } else {
        nearest_note(time_ms, bpm) % 3
    };
    let tip = frame::tr(if synced {
        "face.delay.feel_tip"
    } else {
        "face.delay.feel_free"
    });
    let idle = if synced { p.label } else { idle_ink(p) };
    let (x, y, w, h) = FEEL;
    let words = [
        "face.delay.feel.0",
        "face.delay.feel.1",
        "face.delay.feel.2",
    ];
    for (i, key) in words.into_iter().enumerate() {
        let left = x + FEEL_STEP * i as f32;
        let r = m.r(left, y, w, h);
        hits.feel[i] = r;
        let on = i == chosen;
        let makes = if synced {
            3 * (set / 3) + i
        } else {
            nearest_base(time_ms, bpm, i)
        };
        let (id, word) = (("delay-feel", i), frame::tr(key));
        let (clicked, st) = press(host, ui, s, r, id, "note", word, on && synced, tip);
        with_brush(ui.painter(), |b| {
            let (ink, small) = if synced {
                key_body(b, m, p, r, on, st.hovered);
                if on {
                    (p.key_on, p.key_on)
                } else {
                    (p.label, mix(p.dim, p.label, 0.45))
                }
            } else {
                if on {
                    let line = mix(p.plate, idle, 0.75);
                    b.rrect_stroke(r.shrink(0.5 * m.k), m.s(4.0), m.k, line);
                }
                let ink = if st.hovered { p.label } else { idle };
                (ink, ink)
            };
            let cx = left + w * 0.5;
            note(b, s, m, (cx, y + 36.0), ink, (makes / 3, i));
            let c = Align2::CENTER_CENTER;
            let weight = if synced {
                Weight::SemiBold
            } else {
                Weight::Medium
            };
            let name = Words::new(11.5, ink).weight(weight);
            name.put(b, s, m, (cx, y + 62.0), w - 4.0, c, Src::Key(key));
            buf.clear();
            write_time(buf, synced_ms(makes, bpm));
            let time = Words::new(11.0, small).mono_strong();
            time.put(b, s, m, (cx, y + 80.0), w - 4.0, c, Src::Str(buf));
            if st.focused {
                focus_ring(b, r, m.s(4.0), s);
            }
        });
        if !clicked {
            continue;
        }
        if !synced {
            let to = [("sync", 1.0), ("note", makes as f32)];
            host.set_many(&to, "cmd.delay_sync_on");
        } else if !on {
            host.set("note", makes as f32, None);
        }
    }
}

/// A feel key in use: raised off the plate, the chosen one lit.
fn key_body(b: &mut Brush, m: &Map, p: &DelayInk, r: Rect, on: bool, hovered: bool) {
    let (k, radius) = (m.k, m.s(4.0));
    let under = r.translate(egui::vec2(0.0, 1.5 * k));
    b.rrect(under, radius, Fill::Solid(with_alpha(p.black, 0.35)));
    let (metal, up, down) = if on {
        (p.acc, 0.14, 0.06)
    } else {
        (p.key, if hovered { 0.16 } else { 0.10 }, 0.18)
    };
    let fill = Fill::V(mix(metal, p.white, up), mix(metal, p.black, down));
    b.rrect(r, radius, fill);
    b.rrect_stroke(r, radius, k, p.plate_edge);
    let lit = with_alpha(p.white, if on || p.light { 0.35 } else { 0.14 });
    let (x0, x1) = (r.left() + radius, r.right() - radius);
    b.hline(x0, x1, r.top() + 1.2 * k, k, lit);
}

/// The sides on a vertical rocker, ping-pong over both, each with its small picture: the
/// repeats crossing from side to side, or falling on the two alike.
pub(super) fn sides(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &DelayInk,
    hits: &mut Hits,
) {
    let (x, y, w, h) = SIDES;
    let half = h * 0.5;
    let on = usize::from(host.spec().get("ping_pong") < 0.5);
    let top = y + 3.0 + (half - 2.0) * on as f32;
    with_brush(ui.painter(), |b| {
        rocker(b, m, p, SIDES, (x + 3.0, top, w - 6.0, half - 4.0), 5.0);
    });
    let tip = frame::tr("face.delay.sides_tip");
    let words = ["face.delay.ping_pong", "face.delay.both"];
    for (i, key) in words.into_iter().enumerate() {
        let r = m.r(x, y + half * i as f32, w, half);
        hits.sides[i] = r;
        let (id, word) = (("delay-sides", i), frame::tr(key));
        let (clicked, st) = press(host, ui, s, r, id, "ping_pong", word, i == on, tip);
        with_brush(ui.painter(), |b| {
            let ink = half_ink(p, i == on, st);
            let mid = y + half * (i as f32 + 0.5);
            for j in 0..4 {
                let bx = x + w * 0.5 - 21.0 + 14.0 * j as f32;
                let long = 11.0 - 2.2 * j as f32;
                for (sign, side) in [(-1.0, 0), (1.0, 1)] {
                    if i == 1 || j % 2 == side {
                        let a = m.p(bx, mid - 10.0 + 2.0 * sign);
                        let z = m.p(bx, mid - 10.0 + (2.0 + long) * sign);
                        b.segment(a, z, 3.0 * m.k, ink, false);
                    }
                }
            }
            let t = Words::new(11.0, ink).strong().caps(0.33);
            let at = (x + w * 0.5, mid + 23.0);
            t.put(b, s, m, at, w - 6.0, Align2::CENTER_CENTER, Src::Key(key));
            if st.focused {
                focus_ring(b, r, m.s(4.0), s);
            }
        });
        if clicked && i != on {
            host.set("ping_pong", if i == 0 { 1.0 } else { 0.0 }, None);
        }
    }
}
