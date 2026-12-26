//! The music desk's *The piano* ([`super`]): drawings that are the controls. The lid from
//! the side at its real angle (the scene's own: 36° on a grand's full stick, 20° on the
//! short one, an upright's top 24°), its tip the handle; where you listen along the stage,
//! the player where the scene puts the bench (35 %); the source's microphones as the
//! instrument mixer's faders lying down, on the mixer's own law (0 dB at 84 % of the
//! travel, +6 dB at its end); the pedals and the foot on them; the dampers on the
//! strings against the pedal, from the voice's law.

use super::parts::{
    cap_inks, handle, heading, id, lacquer, lane_marks, lines, mono, number, press, put,
    put_within, sans, tw, value_right, value_width, Ctl, Cx, Hand, TITLE_Y,
};
use super::{Face, Hits};
use crate::app::CantusApp;
use crate::i18n::{t, tf};
use crate::kit::cell::CellLook;
use crate::kit::color::{mix, with_alpha};
use crate::kit::hint::{self, Caps};
use crate::kit::{focus_ring, with_brush, Brush, Fill, State, Style};
use crate::scene::piano::{GRAND_LID, SHORT_STICK, UPRIGHT_LID};
use crate::views::fx::board as bd;
use crate::views::inst::chorda_source::strip::display_name;
use crate::views::inst::inst_mixer::db_text;
use crate::views::mixer::look::law;
use cantus_core::inst::chorda_look::{self as look, Body};
use cantus_core::inst::chorda_source as cs;
use cantus_core::inst_out::{key, OutputField};
use cantus_dsp::chorda::voice::pedal_contact;
use cantus_engine::inst::chorda::{settings_from, values_of};
use egui::{pos2, vec2, Align2, Pos2, Rect, Sense, Vec2};

/// The panel on the board; its words' left edge and width.
const X: f32 = 871.0;
const Y: f32 = 36.0;
const W: f32 = 240.0;
const H: f32 = 611.0;
const IX: f32 = X + 14.0;
const IW: f32 = W - 28.0;
/// Where the player sits along Perspective (the scene's own: `scene::gear`).
const PLAYER: f32 = 0.35;
/// The microphones shown, a row each.
const ROWS: usize = 5;

/// The panel.
pub(super) fn panel(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    c: &Cx<'_>,
    face: &mut Face,
    now: &super::super::Now,
) {
    let ctx = ui.ctx().clone();
    with_brush(ui.painter(), |b| {
        lacquer(b, c, (X, Y, W, H));
        let title = t("chorda_source.play.title");
        heading(b, c, (IX, Y + TITLE_Y, IW), 13.0, &title, "");
        let dim = sans(11.0, c.p.dim, false);
        let said = t("chorda_source.play.finishes");
        for (i, line) in lines(&ctx, c, &dim, &said, IW).iter().take(2).enumerate() {
            let at = (IX, Y + 40.0 + 14.0 * i as f32);
            put(b, c, dim, at, Align2::LEFT_CENTER, line);
        }
    });
    lid(app, ui, c, &mut face.hits);
    with_brush(ui.painter(), |b| {
        let (title, note) = (
            t("chorda_source.play.persp"),
            t("chorda_source.play.persp_note"),
        );
        heading(b, c, (IX, Y + 168.0, IW), 12.5, &title, &note);
    });
    stage(app, ui, c, &mut face.hits);
    mics(app, ui, c, face);
    pedals(app, ui, c, &mut face.hits, now);
    dampers(ui, c, &mut face.hits, now);
}

// ---- the lid -------------------------------------------------------------------------------

/// The hinge, on the spine's side, and the lid's length, board points.
const HINGE: (f32, f32) = (IX + 40.0, Y + 142.0);
const LID: f32 = 96.0;
/// The lid's stops on its travel: a grand's closed, short stick and full stick; an
/// upright's top, closed and open.
const STICKS: [(f32, &str); 3] = [
    (0.0, "chorda_source.play.lid_closed"),
    (SHORT_STICK / GRAND_LID, "chorda_source.play.lid_short"),
    (1.0, "chorda_source.play.lid_full"),
];
const TOP: [(f32, &str); 2] = [(0.0, "chorda.lid.closed"), (1.0, "chorda.lid.open")];

/// The lid to scale from the side: the case's rim, the lid at its angle on its stick, its
/// stops named where its tip passes (a click sets one), the tip the handle.
fn lid(app: &mut CantusApp, ui: &mut egui::Ui, c: &Cx<'_>, hits: &mut Hits) {
    let (m, p) = (c.m, c.p);
    let k = m.k;
    let upright = look::of(c.spec).body == Body::Upright;
    let full = if upright { UPRIGHT_LID } else { GRAND_LID };
    let stops: &[(f32, &str)] = if upright { &TOP } else { &STICKS };
    let hinge = m.p(HINGE.0, HINGE.1);
    // The lid's point `r` board points from the hinge when it stands at `v`.
    let on = move |v: f32, r: f32| hinge + Vec2::angled(-(v * full).to_radians()) * r * k;
    let set = c.spec.get("lid");
    let title = t("chorda_source.play.lid");
    with_brush(ui.painter(), |b| {
        let bold = sans(12.0, p.label, true);
        put(b, c, bold, (IX, Y + 82.0), Align2::LEFT_CENTER, &title);
    });
    let degrees = move |v: f32, b: &mut String| {
        use std::fmt::Write as _;
        let _ = write!(b, "{:.0}\u{b0}", v * full);
    };
    let paint = |b: &mut Brush, _: Rect, _: &Style, st: State, l: &CellLook<'_>| {
        let v = bd::look(l).map_or(0.0, |q| q.value);
        let (rim, wood) = if p.light {
            (p.key_b, p.ink)
        } else {
            (mix(p.laq, p.black, 0.45), mix(p.laq, p.black, 0.5))
        };
        b.rrect(
            m.r(HINGE.0 - 6.0, HINGE.1, LID + 8.0, 8.0),
            2.0 * k,
            Fill::Solid(rim),
        );
        for (f, _) in stops.iter().filter(|(f, _)| (f - v).abs() > 0.012) {
            b.circle(on(*f, LID), 2.4 * k, Fill::Solid(p.dim));
        }
        if !upright && v > 0.04 {
            // The stick it rests on, from the rim.
            let foot = hinge + vec2(LID * 0.62 * k, 0.0);
            b.segment(foot, on(v, LID * 0.62), 1.6 * k, p.dim, false);
        }
        let tip = on(v, LID);
        b.segment(hinge, tip, 5.0 * k, wood, true);
        let up = vec2(0.0, -1.6 * k);
        let edge = with_alpha(mix(p.gold, p.white, 0.2), 0.7);
        b.segment(hinge + up, tip + up, k, edge, false);
        let a = (v * full).to_radians();
        b.arc(hinge, 26.0 * k, -a, 0.0, 1.2 * k, p.gold, false);
        // The angle under the lid while there is room for it, over it when it is low.
        let y = if v * full >= 25.0 {
            HINGE.1 - 4.0
        } else {
            HINGE.1 - a.tan() * 54.0 - 7.0
        };
        let ink = mono(11.0, p.gold_t);
        let at = (HINGE.0 + 30.0, y);
        put(b, c, ink, at, Align2::LEFT_CENTER, l.value);
        lane_marks(b, c, l, &|f, i| on(f, LID - 9.0 - 3.0 * i as f32));
        handle(b, c, tip, 6.0, st, false);
        if st.focused {
            focus_ring(
                b,
                Rect::from_center_size(tip, Vec2::splat(18.0 * k)),
                9.0 * k,
                c.s,
            );
        }
    };
    // The angle's words: the cell's typing field, in the 212 × 82 of the drawing.
    fn typed(r: Rect, _: &Style) -> Rect {
        let k = r.height() / 82.0;
        Rect::from_min_size(r.min + vec2(66.0, 56.0) * k, vec2(48.0, 18.0) * k)
    }
    // The angle the pointer is at round the hinge, held by the sticks within 2°.
    let at = move |q: Pos2| {
        let d = q - hinge;
        let a = (-d.y).atan2(d.x).to_degrees().clamp(0.0, full);
        let held = if upright { full } else { SHORT_STICK };
        let a = [0.0, held, full]
            .into_iter()
            .find(|s| (a - s).abs() < 2.0)
            .unwrap_or(a);
        a / full
    };
    number(
        app,
        ui,
        c,
        hits,
        Ctl {
            key: "lid",
            rect: m.r(IX, Y + 70.0, IW, 82.0),
            value: typed,
            paint: &paint,
            hand: Hand::At(&at),
            name: Some(&title),
            tip: Some(&t("chorda_source.play.tip_lid")),
            format: Some(&degrees),
        },
    );
    for (i, (f, word)) in stops.iter().enumerate() {
        let on_it = (set - f).abs() <= 0.012;
        let word = t(word);
        let wd = if on_it {
            sans(11.5, p.ink, true)
        } else {
            sans(11.0, p.dim, false)
        };
        let a = (f * full).to_radians();
        let at = (
            HINGE.0 + LID * a.cos() + 12.0,
            HINGE.1 - LID * a.sin() + 4.0,
        );
        let w = tw(ui.ctx(), c, &wd, &word);
        let r = m.r(at.0 - 2.0, at.1 - 12.0, w + 4.0, 16.0);
        let resp = press(ui, id(c.track, ("lid", i)), r, &title, &word);
        let st = State::of(&resp, on_it);
        with_brush(ui.painter(), |b| {
            let wd = if st.hovered && !on_it {
                sans(11.0, p.ink, false)
            } else {
                wd
            };
            put(b, c, wd, at, Align2::LEFT_CENTER, &word);
            if st.focused {
                focus_ring(b, r, 3.0 * k, c.s);
            }
        });
        if resp.clicked() && !on_it {
            app.set_inst_value(c.track, "lid", *f, false);
        }
        hits.note(format!("lid.{i}"), r);
    }
}

// ---- where you listen ------------------------------------------------------------------------

/// Where you listen, along the stage: the hammers inside the case, the player on the bench,
/// the audience's seats, each named where it is (a click goes there); the dot the handle.
fn stage(app: &mut CantusApp, ui: &mut egui::Ui, c: &Cx<'_>, hits: &mut Hits) {
    let (m, p) = (c.m, c.p);
    let k = m.k;
    let (x0, w, ty) = (IX + 4.0, IW - 8.0, Y + 218.0);
    let name = t("chorda_source.play.where");
    let paint = |b: &mut Brush, _: Rect, _: &Style, st: State, l: &CellLook<'_>| {
        let v = bd::look(l).map_or(0.0, |q| q.value);
        let label = sans(12.0, p.label, false);
        put(b, c, label, (IX, Y + 188.0), Align2::LEFT_CENTER, &name);
        value_right(b, c, (IX + IW, Y + 188.0), 12.0, l.value);
        lane(b, c, (x0, ty, w), v);
        for f in [0.0, PLAYER, 1.0] {
            let x = x0 + w * f;
            b.segment(m.p(x, ty - 7.0), m.p(x, ty + 7.0), 1.2 * k, p.dim, false);
        }
        // The three places, small over the track.
        for i in 0..4 {
            let r = m.r(x0 + 4.0 + 5.0 * i as f32, ty - 21.0, 3.0, 9.0);
            b.rrect(r, k, Fill::Solid(p.dim));
        }
        let bx = x0 + w * PLAYER;
        b.circle(m.p(bx, ty - 19.0), 3.2 * k, Fill::Solid(p.dim));
        b.rrect(
            m.r(bx - 6.0, ty - 15.0, 12.0, 4.0),
            1.5 * k,
            Fill::Solid(p.dim),
        );
        for i in 0..3 {
            let r = m.r(x0 + w - 22.0 + 8.0 * i as f32, ty - 17.0, 6.0, 6.0);
            b.rrect_stroke(r, 1.5 * k, 1.1 * k, p.dim);
        }
        let at = |f: f32, i: usize| m.p(x0 + w * f, ty + 9.5 + 2.6 * i as f32);
        lane_marks(b, c, l, &at);
        let q = m.p(x0 + w * v, ty);
        handle(b, c, q, 7.0, st, false);
        if st.focused {
            focus_ring(
                b,
                Rect::from_center_size(q, Vec2::splat(20.0 * k)),
                10.0 * k,
                c.s,
            );
        }
    };
    fn typed(r: Rect, _: &Style) -> Rect {
        let k = r.height() / 56.0;
        Rect::from_min_size(pos2(r.right() - 48.0 * k, r.top()), vec2(48.0, 17.0) * k)
    }
    let (a, z) = (m.p(x0, 0.0).x, m.p(x0 + w, 0.0).x);
    let at = move |q: Pos2| ((q.x - a) / (z - a)).clamp(0.0, 1.0);
    number(
        app,
        ui,
        c,
        hits,
        Ctl {
            key: "persp",
            rect: m.r(IX, Y + 176.0, IW, 56.0),
            value: typed,
            paint: &paint,
            hand: Hand::At(&at),
            name: Some(&name),
            tip: Some(&t("chorda_source.play.tip_persp")),
            format: None,
        },
    );
    // The names under their places: the player's a little aside where its neighbour needs
    // the room.
    let words = [
        t("chorda_source.name.hammers"),
        t("chorda_source.name.player"),
        t("chorda_source.name.audience"),
    ];
    let dim = sans(11.0, p.dim, false);
    let ws: Vec<f32> = words.iter().map(|s| tw(ui.ctx(), c, &dim, s)).collect();
    let last = x0 + w - ws[2];
    let mid = (x0 + w * PLAYER - ws[1] * 0.5)
        .max(x0 + ws[0] + 9.0)
        .min(last - 9.0 - ws[1]);
    for (i, ((word, x), f)) in words
        .iter()
        .zip([x0, mid, last])
        .zip([0.0, PLAYER, 1.0])
        .enumerate()
    {
        let r = m.r(x - 3.0, ty + 12.0, ws[i] + 6.0, 15.0);
        let resp = press(ui, id(c.track, ("persp", i)), r, &name, word);
        let st = State::of(&resp, false);
        with_brush(ui.painter(), |b| {
            let ink = if st.hovered { p.ink } else { p.dim };
            let wd = sans(11.0, ink, false);
            put(b, c, wd, (x, ty + 22.0), Align2::LEFT_CENTER, word);
            if st.focused {
                focus_ring(b, r, 3.0 * k, c.s);
            }
        });
        if resp.clicked() {
            app.set_inst_value(c.track, "persp", f, false);
        }
        hits.note(format!("persp.{i}"), r);
    }
}

/// A track lying down from (`x`, `y`), `w` long, gold up to `v`.
fn lane(b: &mut Brush, c: &Cx<'_>, (x, y, w): (f32, f32, f32), v: f32) {
    let (m, k) = (c.m, c.m.k);
    b.segment(m.p(x, y), m.p(x + w, y), 4.0 * k, c.p.track, true);
    if v > 0.002 {
        b.segment(m.p(x, y), m.p(x + w * v, y), 4.0 * k, c.p.gold, true);
    }
}

// ---- the microphones -------------------------------------------------------------------------

/// The microphones of what plays — the model's five, a pack's own that are loaded — as the
/// instrument mixer's faders lying down: the same levels, the same law.
fn mics(app: &mut CantusApp, ui: &mut egui::Ui, c: &Cx<'_>, face: &mut Face) {
    let (m, p) = (c.m, c.p);
    let ctx = ui.ctx().clone();
    let recorded = cs::has_zones(c.spec);
    // A pack's outputs are read from its zones (thousands of keys): again only when the
    // song changed. The source list may have changed it earlier in this very frame, and `spec`
    // is still the song as it was read: they are kept under that one.
    if face.outs.as_ref().map(|o| o.0) != Some(c.read) {
        let on = |o: &cs::SourceOutput| c.spec.get(&key(o.id, OutputField::On)) >= 0.5;
        let outs: Vec<(String, String)> = cs::outputs(c.spec)
            .iter()
            .filter(|o| on(o))
            .map(|o| (key(o.id, OutputField::Level), o.name.clone()))
            .collect();
        face.outs = Some((c.read, outs));
    }
    let outs = face.outs.take().unwrap_or_default();
    let hits = &mut face.hits;
    let label = sans(11.5, p.label, false);
    let names: Vec<String> = outs
        .1
        .iter()
        .take(ROWS)
        .map(|(_, n)| display_name(n))
        .collect();
    let widest = names
        .iter()
        .map(|n| tw(&ctx, c, &label, n) + 10.0)
        .fold(78.0, f32::max)
        .min(112.0);
    with_brush(ui.painter(), |b| {
        let title = t("chorda_source.play.in_mixer");
        let bold = sans(11.5, p.label, true);
        let at = (IX, Y + 266.0);
        put(
            b,
            c,
            bold,
            at,
            Align2::LEFT_CENTER,
            title.trim_end_matches(':'),
        );
    });
    let tip = if !recorded && !cs::MODEL_RENDERS_OUTPUTS {
        t("chorda_source.mixer.model_note")
    } else {
        t("face.chorda.mic_tip")
    };
    for (i, ((level, _), name)) in outs.1.iter().zip(&names).enumerate() {
        fader(app, ui, c, hits, i, level, name, widest, &tip);
    }
    let more = outs.1.len().saturating_sub(ROWS);
    let note = if more > 0 {
        tf("face.chorda.more_mics", &[("n", &more)])
    } else if recorded {
        String::new()
    } else if cs::MODEL_RENDERS_OUTPUTS {
        t("chorda_source.play.own_faders")
    } else {
        t("face.chorda.together")
    };
    with_brush(ui.painter(), |b| {
        let dim = sans(11.0, p.dim, false);
        put(b, c, dim, (IX, Y + 384.0), Align2::LEFT_CENTER, &note);
    });
    hits.read("mics.note", note);
    face.outs = Some(outs);
    // The mixer itself.
    let word = t("chorda_source.play.open_mixer");
    let link = sans(12.0, p.link, true);
    let w = tw(&ctx, c, &link, &word);
    let r = m.r(IX + IW - w - 4.0, Y + 397.0, w + 8.0, 19.0);
    let tip = t("chorda_source.play.open_mixer_tip");
    let resp = press(ui, id(c.track, "mixer"), r, &word, &tip);
    let st = State::of(&resp, false);
    with_brush(ui.painter(), |b| {
        let link = if st.hovered {
            sans(12.0, p.ink, true)
        } else {
            link
        };
        let at = (IX + IW, Y + 410.0);
        put(b, c, link, at, Align2::RIGHT_CENTER, &word);
        if st.focused {
            focus_ring(b, r, 3.0 * m.k, c.s);
        }
    });
    if resp.clicked() {
        app.inst.view = crate::views::inst::View::Mixer;
    }
    face.hits.note("mixer", r);
}

/// One microphone: its name, its level on the mixer's law lying down, its value.
#[allow(clippy::too_many_arguments)]
fn fader(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    c: &Cx<'_>,
    hits: &mut Hits,
    i: usize,
    level: &str,
    name: &str,
    column: f32,
    tip: &str,
) {
    let (m, p) = (c.m, c.p);
    let k = m.k;
    let cy = Y + 285.0 + 19.0 * i as f32;
    let (x0, x1) = (IX + column, IX + IW - 56.0);
    let place = |db: f32| x0 + (x1 - x0) * (1.0 - law::frac(db));
    let paint = |b: &mut Brush, r: Rect, _: &Style, st: State, l: &CellLook<'_>| {
        let info = c.spec.kind.param(level);
        let db = |f: f32| info.map_or(0.0, |i| i.min + (i.max - i.min) * f);
        let v = bd::look(l).map_or(0.0, |q| db(q.value));
        let label = sans(11.5, if st.hovered { p.ink } else { p.label }, false);
        put_within(b, c, label, (IX, cy + 4.0), column - 8.0, name);
        let slot = mix(p.track, p.black, 0.2);
        b.rrect(m.r(x0, cy - 2.0, x1 - x0, 4.0), 2.0 * k, Fill::Solid(slot));
        let x = place(v);
        if x > x0 + 0.5 {
            b.rrect(
                m.r(x0, cy - 2.0, x - x0, 4.0),
                2.0 * k,
                Fill::Solid(with_alpha(p.gold, 0.85)),
            );
        }
        let zero = place(0.0);
        b.segment(m.p(zero, cy - 7.0), m.p(zero, cy + 7.0), k, p.dim, false);
        lane_marks(b, c, l, &|f, _| m.p(place(db(f)), cy + 7.5));
        let cap = m.r(x - 4.5, cy - 7.0, 9.0, 14.0);
        if st.hovered || st.active {
            let halo = with_alpha(p.gold, 0.28);
            b.rrect(cap.expand(2.0 * k), 4.0 * k, Fill::Solid(halo));
        }
        let (hi, lo) = cap_inks(p);
        b.rrect(cap, 2.5 * k, Fill::V(hi, lo));
        b.rrect_stroke(cap, 2.5 * k, k, p.edge);
        b.segment(m.p(x, cy - 4.0), m.p(x, cy + 4.0), 1.2 * k, p.key_b, false);
        value_right(b, c, (IX + IW, cy + 4.0), 11.5, l.value);
        if st.focused {
            focus_ring(b, r, 3.0 * k, c.s);
        }
    };
    fn typed(r: Rect, _: &Style) -> Rect {
        let k = r.height() / 19.0;
        Rect::from_min_max(
            pos2(r.right() - 52.0 * k, r.top() + k),
            r.max - vec2(0.0, k),
        )
    }
    let run = (x1 - x0) * k;
    let by = move |v: f32, d: Vec2, fine: f32| {
        let f = (1.0 - law::frac(v) + d.x * fine / run).clamp(0.0, 1.0);
        law::db_at(1.0 - f)
    };
    let read = |v: f32, b: &mut String| {
        let said = db_text(v);
        b.push_str(if said.is_empty() {
            "\u{2212}\u{221e}"
        } else {
            &said
        });
        b.push_str(" dB");
    };
    let said = format!("{name} \u{b7} {}", t("inst_mixer.level"));
    number(
        app,
        ui,
        c,
        hits,
        Ctl {
            key: level,
            rect: m.r(IX, cy - 9.5, IW, 19.0),
            value: typed,
            paint: &paint,
            hand: Hand::By(&by),
            name: Some(&said),
            tip: Some(tip),
            format: Some(&read),
        },
    );
}

// ---- the pedals ------------------------------------------------------------------------------

/// The three pedals, a row each as the microphones': the name whole, the slider, the value.
fn pedals(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    c: &Cx<'_>,
    hits: &mut Hits,
    now: &super::super::Now,
) {
    let ctx = ui.ctx().clone();
    with_brush(ui.painter(), |b| {
        let (title, note) = (t("chorda.pedals"), t("chorda_source.play.pedals_note"));
        heading(b, c, (IX, Y + 440.0, IW), 12.5, &title, &note);
    });
    let soft = format!(
        "{} {}",
        t("chorda_source.play.tip_soft"),
        t("face.chorda.foot_dot")
    );
    let rows = [
        (
            "pedal",
            t("chorda_source.play.sustain"),
            t("chorda_source.play.tip_sustain"),
            Foot::On(now.pedal),
        ),
        (
            "una",
            t("chorda_source.play.soft"),
            soft,
            Foot::Apart(now.soft),
        ),
        (
            "damper",
            t("chorda.damper"),
            t("chorda_source.play.tip_dampers"),
            Foot::None,
        ),
    ];
    // One column for the names and one for the values: a slider's handle, 6 round, stands 6
    // clear of both at its ends.
    let label = sans(12.0, c.p.label, false);
    let widest = rows
        .iter()
        .map(|(_, word, ..)| tw(&ctx, c, &label, word))
        .fold(0.0, f32::max);
    let figures = value_width(&ctx, c, 12.0, "100%");
    let run = (IX + widest + 12.0, IX + IW - figures - 12.0);
    for (i, (key, word, tip, foot)) in rows.iter().enumerate() {
        let y = Y + 463.0 + 22.0 * i as f32;
        pedal(app, ui, c, hits, key, (y, run), (word, tip), *foot);
    }
}

/// What the player's foot, as the engine has it (0 up … 1 down), is to a row of [`pedals`].
#[derive(Copy, Clone)]
enum Foot {
    /// No foot moves it.
    None,
    /// The row is the pedal's place, and the foot is on it: the further down of the two.
    On(f32),
    /// The row sets how far the pedal acts, not where it is: the foot is a dot of its own.
    Apart(f32),
}

/// One pedal on the baseline `y`: its name, a slider along `run` (board x) and its value.
/// Sustain's is where the pedal is now — the player's foot or where it is set, whichever is
/// further down, the set place a notch under a foot that holds it further; Soft's is its
/// depth, the foot a dot along it.
#[allow(clippy::too_many_arguments)]
fn pedal(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    c: &Cx<'_>,
    hits: &mut Hits,
    key: &str,
    (y, run): (f32, (f32, f32)),
    (word, tip): (&str, &str),
    foot: Foot,
) {
    let (m, p) = (c.m, c.p);
    let k = m.k;
    let (x, w) = (run.0, run.1 - run.0);
    let ty = y - 4.0;
    let place = move |v: f32| match foot {
        Foot::On(f) => v.max(f),
        Foot::None | Foot::Apart(_) => v,
    };
    let paint = |b: &mut Brush, _: Rect, _: &Style, st: State, l: &CellLook<'_>| {
        let v = bd::look(l).map_or(0.0, |q| q.value);
        let shown = place(v);
        let label = sans(12.0, p.label, false);
        put(b, c, label, (IX, y), Align2::LEFT_CENTER, word);
        let said = format!("{:.0}%", shown * 100.0);
        value_right(b, c, (IX + IW, y), 12.0, &said);
        lane(b, c, (x, ty, w), shown);
        if shown > v + 0.005 {
            let nx = x + w * v;
            b.segment(m.p(nx, ty - 5.0), m.p(nx, ty + 5.0), 1.5 * k, p.ink, false);
        }
        lane_marks(b, c, l, &|f, i| m.p(x + w * f, ty - 6.5 - 2.4 * i as f32));
        let q = m.p(x + w * shown, ty);
        handle(b, c, q, 6.0, st, true);
        if let Foot::Apart(f) = foot {
            let q = m.p(x + w * f.clamp(0.0, 1.0), ty);
            b.circle(q, 3.2 * k, Fill::Solid(p.gold));
            b.circle_stroke(q, 3.2 * k, k, p.edge);
        }
        if st.focused {
            focus_ring(
                b,
                Rect::from_center_size(q, Vec2::splat(18.0 * k)),
                9.0 * k,
                c.s,
            );
        }
    };
    fn typed(r: Rect, _: &Style) -> Rect {
        let k = r.height() / 22.0;
        let min = pos2(r.right() - 44.0 * k, r.top() + 2.0 * k);
        Rect::from_min_size(min, vec2(44.0, 18.0) * k)
    }
    let (a, z) = (m.p(x, 0.0).x, m.p(x + w, 0.0).x);
    // Taken on its slider it goes under the pointer; by its name or its value, it moves with
    // it from where it is.
    let (from, by) = ui.input(|i| (i.pointer.press_origin(), i.pointer.delta().x));
    let taken = from.is_none_or(|q| q.x > a - 9.0 * k && q.x < z + 9.0 * k);
    let was = c.spec.get(key);
    let at = move |q: Pos2| {
        let v = if taken {
            (q.x - a) / (z - a)
        } else {
            was + by / (z - a)
        };
        v.clamp(0.0, 1.0)
    };
    number(
        app,
        ui,
        c,
        hits,
        Ctl {
            key,
            rect: m.r(IX, y - 15.0, IW, 22.0),
            value: typed,
            paint: &paint,
            hand: Hand::At(&at),
            name: Some(word),
            tip: Some(tip),
            format: None,
        },
    );
    let shown = place(was);
    hits.note(format!("{key}.lane"), m.r(x, ty - 6.0, w, 12.0));
    hits.read(&format!("{key}.now"), format!("{:.0}%", shown * 100.0));
    if let Foot::Apart(f) = foot {
        hits.read(&format!("{key}.foot"), format!("{:.0}%", f * 100.0));
    }
}

/// The dampers on the strings against the pedal, from the voice's law (`pedal_contact` ×
/// the grip): the half-pedal band shaded, the dot where the pedal is now.
fn dampers(ui: &egui::Ui, c: &Cx<'_>, hits: &mut Hits, now: &super::super::Now) {
    let (m, p) = (c.m, c.p);
    let k = m.k;
    let ctx = ui.ctx().clone();
    let grip = settings_from(&values_of(c.spec)).0.voice.damper as f32;
    let foot = now.pedal.max(c.spec.get("pedal")).clamp(0.0, 1.0);
    let contact = |x: f32| (pedal_contact(f64::from(x)) as f32 * grip).clamp(0.0, 1.0);
    let (x, y, w, h, pad) = (IX, Y + 536.0, IW, 50.0, 8.0);
    let at = |f: f32| m.p(x + w * f, y + h - pad - (h - 2.0 * pad) * contact(f));
    let said = t("chorda_source.play.dampers_curve");
    let r = m.r(x, y, w, h);
    let resp = ui.interact(r, id(c.track, "dampers"), Sense::hover());
    let pct = format!("{:.0} %", contact(foot) * 100.0);
    if resp.hovered() {
        let words = format!("{pct} {}", t("face.chorda.on_strings"));
        hint::set_text(ui.ctx(), &said, &words, Caps::NONE);
    }
    with_brush(ui.painter(), |b| {
        let dim = sans(11.0, p.dim, false);
        put(b, c, dim, (IX, Y + 530.0), Align2::LEFT_CENTER, &said);
        b.rrect(r, 4.0 * k, Fill::Solid(p.well));
        // Where the contact changes: from 15 % to 65 % of the pedal's travel.
        b.rect(
            m.r(x + w * 0.15, y + 1.0, w * 0.5, h - 2.0),
            Fill::Solid(with_alpha(p.gold, 0.08)),
        );
        b.rrect_stroke(r, 4.0 * k, k, p.edge);
        let pts: [Pos2; 61] = std::array::from_fn(|i| at(i as f32 / 60.0));
        b.polyline(&pts, 1.8 * k, p.ink);
        b.circle(at(foot), 5.0 * k, Fill::Solid(p.gold));
        b.circle_stroke(at(foot), 5.0 * k, k, p.edge);
        // Whole beside the shade, on two lines where one is wider than that; the curve is at
        // its foot there.
        let word = t("face.chorda.on_strings");
        let room = w * 0.35 - 10.0;
        for (i, line) in lines(&ctx, c, &dim, &word, room).iter().enumerate() {
            let end = (x + w - 6.0, y + 14.0 + 13.0 * i as f32);
            put(b, c, dim, end, Align2::RIGHT_CENTER, line);
        }
        let base = y + h + 15.0;
        for (px, align, word) in [
            (x + 4.0, Align2::LEFT_CENTER, "chorda_source.play.up"),
            (
                x + w * 0.4,
                Align2::CENTER_CENTER,
                "chorda_source.play.half",
            ),
            (x + w - 4.0, Align2::RIGHT_CENTER, "chorda_source.play.down"),
        ] {
            put(b, c, dim, (px, base), align, &t(word));
        }
    });
    hits.read("dampers.now", pct);
    hits.note("dampers", r);
}
