//! The frame face's column (the three oscillators as tabs, Position, the oscillator's four
//! knobs) and its strip (filter 1 and the amplifier's envelope), as the board lays them out.

use super::{
    chip_need, column_cell, depth_text, fit_word, fitted, head, head_words, line, mono, mono_bold,
    movers, nb, number, plate, press, put, sans, strip_cell, tag_chip, turn, tw, Cx, Face, Hits,
    Look, RingLook,
};
use crate::app::CantusApp;
use crate::i18n::{t, tf};
use crate::kit::color::{mix, with_alpha};
use crate::kit::text::Src;
use crate::kit::{focus_ring, with_brush, Brush, Fill, State};
use cantus_core::inst::wavetable as model;
use cantus_core::NativeSpec;
use cantus_dsp::unda::filter::{magnitude_db, FilterType};
use egui::{Align2, Color32, Pos2, Rect, Sense};

/// The strip's top and bottom on the board.
pub(super) const SY0: f32 = 398.0;
pub(super) const SY1: f32 = 556.0;
/// The column's edges and the glass's left edge.
const LX0: f32 = 12.0;
const LX1: f32 = 216.0;
const GX0: f32 = 220.0;

fn key(o: usize, field: &str) -> String {
    format!("osc{}.{field}", o + 1)
}

/// The frames of oscillator `o`'s table (1 when it has none to show).
pub(super) fn frames_of(app: &mut CantusApp, spec: &NativeSpec, o: usize) -> usize {
    super::super::osc_view::table_for(&mut app.inst.wavetable, spec, o).map_or(1, |t| t.frames())
}

/// Frame `k` of `n` as Position writes it: `8/25`.
pub(super) fn frame_of(pos: f32, n: usize) -> usize {
    (pos.clamp(0.0, 1.0) * (n.max(1) - 1) as f32).round() as usize
}

// ---- the column ----------------------------------------------------------------------------------

/// The cycle a tab draws small: its oscillator's at its position after its warps (the
/// wavetable), one period of its partials (Partes), its table's at its position (Grana);
/// `n` points, its peak at 1.
fn thumb_cycle(app: &mut CantusApp, spec: &NativeSpec, o: usize, n: usize) -> Vec<f32> {
    let mut out = vec![0.0f32; n];
    let engine = super::super::engines::engine(spec, o);
    let Some(table) = super::super::osc_view::table_for(&mut app.inst.wavetable, spec, o) else {
        return out;
    };
    let pos = spec.get(&key(o, "pos"));
    match engine {
        1 => {
            let parts = super::glass::partials(&table, spec, o);
            for (i, y) in out.iter_mut().enumerate() {
                let x = i as f32 / (n - 1) as f32;
                *y = parts
                    .iter()
                    .map(|(r, a)| a * (std::f32::consts::TAU * r * x).sin())
                    .sum();
            }
        }
        // A cycle closes: n − 1 phases across it, then its first again.
        2 => {
            cantus_dsp::unda::osc::display_cycle(
                &table,
                pos,
                &Default::default(),
                &mut out[..n - 1],
            );
            out[n - 1] = out[0];
        }
        _ => {
            let w = super::super::osc_view::warps(spec, o);
            cantus_dsp::unda::osc::display_cycle(&table, pos, &w, &mut out[..n - 1]);
            out[n - 1] = out[0];
        }
    }
    let peak = out.iter().fold(1e-6f32, |m, v| m.max(v.abs()));
    out.iter_mut().for_each(|v| *v /= peak);
    out
}

/// What a tab says under its table's name: its frame (`8 / 25`), its engine and size
/// (`Partes · 24`, `Grana · 25`), or that it is off.
fn tab_sub(spec: &NativeSpec, o: usize, frames: usize) -> String {
    if spec.get(&key(o, "on")) < 0.5 {
        return t("face.unda.off");
    }
    match super::super::engines::engine(spec, o) {
        1 => format!(
            "{} \u{b7} {}",
            t("unda.engine.partes"),
            spec.get(&key(o, "partials")).round() as usize
        ),
        2 => format!("{} \u{b7} {frames}", t("unda.engine.grana")),
        _ => format!(
            "{} / {frames}",
            frame_of(spec.get(&key(o, "pos")), frames) + 1
        ),
    }
}

/// The chosen tab's outline: open at the right onto the glass, its left corners round.
fn tab_outline(m: &super::Map, y: f32) -> Vec<Pos2> {
    let mut pts = vec![m.p(GX0 + 3.0, y), m.p(LX0 + 14.0, y)];
    for i in 1..=6 {
        let a = std::f32::consts::FRAC_PI_2 * i as f32 / 6.0;
        pts.push(m.p(LX0 + 14.0 - 8.0 * a.sin(), y + 8.0 - 8.0 * a.cos()));
    }
    pts.push(m.p(LX0 + 6.0, y + 34.0));
    for i in 1..=6 {
        let a = std::f32::consts::FRAC_PI_2 * i as f32 / 6.0;
        pts.push(m.p(LX0 + 14.0 - 8.0 * a.cos(), y + 34.0 + 8.0 * a.sin()));
    }
    pts.push(m.p(GX0 + 3.0, y + 42.0));
    pts
}

/// The pill switch (the board's `power`): on, lit with its knob right.
#[allow(clippy::too_many_arguments)]
fn pill(
    b: &mut Brush,
    m: &super::Map,
    (x, y): (f32, f32),
    on: bool,
    (fill_on, fill_off, edge, knob_on, knob_off): (Color32, Color32, Color32, Color32, Color32),
    hovered: bool,
    acc: Color32,
) {
    let k = m.k;
    let r = m.r(x, y, 24.0, 13.0);
    b.rrect(r, 6.5 * k, Fill::Solid(if on { fill_on } else { fill_off }));
    b.rrect_stroke(r, 6.5 * k, k, if hovered { acc } else { edge });
    let c = m.p(x + if on { 17.5 } else { 6.5 }, y + 6.5);
    b.circle(c, 4.6 * k, Fill::Solid(if on { knob_on } else { knob_off }));
}

/// One oscillator's tab: its switch, number, table, frame and cycle; the chosen one open onto
/// the glass. A click on it shows that oscillator; a click on its switch turns it on or off.
fn tab(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    cx: &Cx<'_>,
    hits: &mut Hits,
    spec: &NativeSpec,
    i: usize,
    sel: bool,
) {
    let ctx = ui.ctx().clone();
    let (s, m, p) = (cx.s, &cx.m, &cx.p);
    let k = m.k;
    let y = 42.0 + i as f32 * 46.0;
    let on = spec.get(&key(i, "on")) >= 0.5;
    let frames = frames_of(app, spec, i);
    let name = super::super::osc_view::table_name(spec, i);
    let sub = tab_sub(spec, i, frames);
    let cycle = thumb_cycle(app, spec, i, 96);
    let title = tf("face.unda.osc", &[("n", &(i + 1).to_string())]);
    let body = m.r(LX0 + 6.0, y, LX1 - LX0 - 12.0, 42.0);
    let resp = press(
        ui,
        egui::Id::new(("unda-front-tab", cx.track.0, i)),
        body,
        &title,
        &t("face.unda.tab_tip"),
    );
    let sw = m.r(LX0 + 12.0, y + 12.5, 28.0, 17.0);
    let power = format!("osc{}.on", i + 1);
    let presp = press(
        ui,
        egui::Id::new(("unda-front-power", cx.track.0, i)),
        sw,
        &title,
        &t("face.unda.power_tip"),
    );
    let st = State::of(&resp, sel);
    let pst = State::of(&presp, on);
    with_brush(ui.painter(), |b| {
        if sel {
            let pts = tab_outline(m, y);
            b.rrect(m.r(LX0 + 6.0, y, 40.0, 42.0), 8.0 * k, Fill::Solid(p.gl));
            b.rect(
                m.r(LX0 + 20.0, y, GX0 + 3.0 - LX0 - 20.0, 42.0),
                Fill::Solid(p.gl),
            );
            b.polyline(&pts, 1.5 * k, p.gl_edge);
        } else {
            let ground = if st.hovered {
                mix(p.seg, p.acc, 0.10)
            } else {
                p.seg
            };
            b.rrect(body, 8.0 * k, Fill::Solid(ground));
            b.rrect_stroke(body, 8.0 * k, 0.9 * k, p.plate_edge);
        }
        let (ink, dim) = if sel {
            (p.gl_ink, p.gl_dim)
        } else if on {
            (p.label, p.dim)
        } else {
            (p.dim, p.dim)
        };
        let lit = if sel { p.cy } else { p.acc };
        pill(
            b,
            m,
            (LX0 + 14.0, y + 14.5),
            on,
            (lit, p.seg, if sel { p.gl_dim } else { p.rim }, p.gl, p.rim),
            pst.hovered,
            p.acc,
        );
        put(
            b,
            s,
            m,
            mono_bold(13.0, ink),
            (LX0 + 45.0, y + 18.0),
            14.0,
            Align2::LEFT_CENTER,
            &(i + 1).to_string(),
        );
        // The name at the board's 12 always, with the row's whole width for it: the cycle's
        // drawing gives way to a long name (Spanish «De sierra a cuadrada», 115 points) and
        // steps aside altogether where under 20 points would be left of it.
        let room = LX1 - 14.0 - 10.0 - (LX0 + 57.0);
        let wd = sans(12.0, ink, true);
        let name_end = LX0 + 57.0 + tw(&ctx, s, m, &wd, Src::Str(&name));
        put(
            b,
            s,
            m,
            wd,
            (LX0 + 57.0, y + 18.0),
            room + 2.0,
            Align2::LEFT_CENTER,
            &name,
        );
        let wd = sans(11.0, dim, false);
        put(
            b,
            s,
            m,
            wd,
            (LX0 + 57.0, y + 33.0),
            room + 2.0,
            Align2::LEFT_CENTER,
            &nb(&sub),
        );
        let col = if sel {
            p.cy
        } else if on {
            p.acc
        } else {
            p.rim
        };
        let tx = (LX1 - 58.0).max(name_end + 10.0);
        let (ty, tw_, th) = (y + 9.0, LX1 - 14.0 - tx, 24.0);
        if tw_ >= 20.0 {
            let n = cycle.len().max(2) - 1;
            let pts: Vec<Pos2> = cycle
                .iter()
                .enumerate()
                .map(|(j, v)| m.p(tx + j as f32 / n as f32 * tw_, ty + th * 0.5 - v * th * 0.5))
                .collect();
            b.polyline(&pts, 1.6 * k, col);
        }
        if st.focused {
            focus_ring(b, body, 8.0 * k, s);
        }
        if pst.focused {
            focus_ring(b, sw, 6.5 * k, s);
        }
    });
    hits.read(&format!("tab.{i}.name"), name.clone());
    hits.read(&format!("tab.{i}.sub"), sub);
    let learning = crate::controllers::stepped_inst(app, ui, cx.track, spec, &power, &presp);
    if presp.clicked() && !learning {
        app.set_inst_value(cx.track, &power, if on { 0.0 } else { 1.0 }, false);
    } else if resp.clicked() && !sel {
        app.inst.wavetable.osc = i;
    }
    hits.note(format!("tab.{i}"), body);
    hits.note(format!("power.{i}"), sw);
}

/// Where the chosen oscillator's position stands now: the newest voice's, when one sounds
/// and the position moves (a source on it, or the voice off the set frame).
pub(super) fn live_pos(cx: &Cx<'_>, spec: &NativeSpec, o: usize, frames: usize) -> Option<f32> {
    use cantus_engine::inst::wavetable::tel;
    if !cx.sounding {
        return None;
    }
    let pos = spec.get(&key(o, "pos"));
    let now = cx.tele[tel::POS + o].clamp(0.0, 1.0);
    let moved = !movers(spec, &cx.p, &key(o, "pos"), pos).is_empty()
        || frame_of(now, frames) != frame_of(pos, frames);
    moved.then_some(now)
}

/// Position, the hero: one big ring with its frame inside and, when it moves, the frame the
/// newest voice plays in magenta; what moves it named by its chip under it.
fn position(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    cx: &Cx<'_>,
    hits: &mut Hits,
    spec: &NativeSpec,
    o: usize,
) {
    let ctx = ui.ctx().clone();
    let (s, m, p) = (cx.s, &cx.m, &cx.p);
    let (x, y, r) = (114.0, 276.0, 58.0);
    let pkey = key(o, "pos");
    let pos = spec.get(&pkey);
    let frames = frames_of(app, spec, o);
    let live = live_pos(cx, spec, o, frames);
    let moves = movers(spec, p, &pkey, pos);
    let arcs: Vec<(f32, f32, Color32)> = moves.iter().map(|mv| (mv.lo, mv.hi, mv.hue)).collect();
    with_brush(ui.painter(), |b| {
        let wd = sans(13.0, p.label, true);
        let word = fit_word(&ctx, s, m, &wd, "unda.pos", 180.0);
        put(b, s, m, wd, (x, 199.0), 184.0, Align2::CENTER_CENTER, &word);
    });
    let fmt = move |v: f32, b: &mut String| {
        use std::fmt::Write as _;
        let _ = write!(b, "{}/{frames}", frame_of(v, frames) + 1);
    };
    let rect = m.r(x - 75.0, y - 75.0, 150.0, 150.0);
    let look = Look::Hero {
        c: m.p(x, y),
        r: m.s(r),
        look: RingLook {
            sw: 6.0,
            tick: (0.70, 0.93),
            bare: false,
        },
        live,
    };
    number(
        app,
        ui,
        cx,
        hits,
        spec,
        &pkey,
        rect,
        look,
        &arcs,
        Some(&fmt),
    );
    let set = format!("{}/{frames}", frame_of(pos, frames) + 1);
    hits.read("pos", set.clone());
    with_brush(ui.painter(), |b| {
        let at = if live.is_some() { y + 6.0 } else { y + 8.0 };
        put(
            b,
            s,
            m,
            mono(22.0, p.ink),
            (x, at),
            100.0,
            Align2::CENTER_CENTER,
            &set,
        );
        if let Some(l) = live {
            let now = tf(
                "face.unda.now",
                &[("k", &(frame_of(l, frames) + 1).to_string())],
            );
            put(
                b,
                s,
                m,
                sans(12.0, p.snd, true),
                (x, y + 25.0),
                100.0,
                Align2::CENTER_CENTER,
                &now,
            );
            hits.read("now", now);
        }
        // What moves it: its chips under it, centred (as many as fit the column).
        let chips: Vec<(String, String, Color32)> = moves
            .iter()
            .map(|mv| (mv.tag.clone(), depth_text(mv), mv.hue))
            .collect();
        let mut shown = Vec::new();
        let mut w = 0.0;
        for (tag, amount, hue) in &chips {
            let cw = chip_need(&ctx, cx, tag, Some(amount));
            if w + cw + if shown.is_empty() { 0.0 } else { 6.0 } > LX1 - LX0 - 20.0 {
                break;
            }
            w += cw + if shown.is_empty() { 0.0 } else { 6.0 };
            shown.push((tag, amount, *hue, cw));
        }
        let mut cxs = x - w * 0.5;
        for (tag, amount, hue, cw) in shown {
            tag_chip(b, &ctx, cx, (cxs, y + 63.0), tag, hue, Some(amount));
            hits.read(
                &format!("mover.{pkey}"),
                format!(
                    "{} {}",
                    crate::views::inst::frame::source_label(tag),
                    amount.replace('\u{a0}', " ")
                ),
            );
            cxs += cw + 6.0;
        }
    });
}

/// The column: the tabs, Position, and the chosen oscillator's four knobs.
pub(super) fn column(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    cx: &Cx<'_>,
    face: &mut Face,
    spec: &NativeSpec,
    o: usize,
) {
    for i in 0..3 {
        tab(app, ui, cx, &mut face.hits, spec, i, i == o);
    }
    position(app, ui, cx, &mut face.hits, spec, o);
    with_brush(ui.painter(), |b| {
        line(
            b,
            &cx.m,
            (LX0 + 14.0, 364.0),
            (LX1 - 14.0, 364.0),
            1.0,
            with_alpha(cx.p.plate_edge, 0.8),
        );
    });
    let cells: [(&str, Option<&str>); 4] = match super::super::engines::engine(spec, o) {
        1 => [
            ("tilt", None),
            ("oddeven", None),
            ("stretch", None),
            ("level", None),
        ],
        2 => [
            ("density", None),
            ("glen", Some("face.unda.length")),
            ("spray", None),
            ("level", None),
        ],
        _ => [
            ("warp1.amt", Some("unda.warp_1")),
            ("warp2.amt", Some("unda.warp_2")),
            ("detune", None),
            ("level", None),
        ],
    };
    for ((field, label), at) in
        cells
            .iter()
            .zip([(66.0, 372.0), (162.0, 372.0), (66.0, 464.0), (162.0, 464.0)])
    {
        column_cell(
            app,
            ui,
            cx,
            &mut face.hits,
            spec,
            &key(o, field),
            at,
            *label,
        );
    }
}

// ---- menus -------------------------------------------------------------------------------------

/// What a menu field was asked: a step back or on, or its list.
#[derive(Copy, Clone, Debug, Default)]
pub(super) struct Asked {
    pub prev: bool,
    pub next: bool,
    pub open: bool,
}

/// A menu field as the board draws it, `‹ name ▾ ›` (`x`, `y`, `w` on the board, 20 tall);
/// `glass` sets it in the glass's inks. `name` notes it for the tests (`name.prev`,
/// `name.next`, `name.menu`); `key` is the parameter it sets (its learn mode, its menu).
#[allow(clippy::too_many_arguments)]
pub(super) fn menu_field(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    cx: &Cx<'_>,
    hits: &mut Hits,
    spec: &NativeSpec,
    (x, y, w): (f32, f32, f32),
    (word, title, key, name): (&str, &str, &str, &str),
    glass: bool,
) -> (Asked, Rect) {
    let ctx = ui.ctx().clone();
    let (s, m, p) = (cx.s, &cx.m, &cx.p);
    let k = m.k;
    let h = 20.0;
    let (ink, ground, edge) = if glass {
        (p.gl_ink, mix(p.gl, p.white, 0.05), p.gl_edge)
    } else {
        (p.ink, p.seg, p.plate_edge)
    };
    let field = m.r(x + 14.0, y, w - 28.0, h);
    let prev = m.r(x, y, 14.0, h);
    let next = m.r(x + w - 14.0, y, 14.0, h);
    let id = |part: &str| egui::Id::new(("unda-front-field", cx.track.0, name, part.to_string()));
    let tip = t("face.unda.menu_field_tip");
    let fr = press(
        ui,
        id("field"),
        field,
        title,
        &format!("{word} \u{b7} {tip}"),
    );
    let pr = press(ui, id("prev"), prev, title, &t("face.unda.prev_tip"));
    let nr = press(ui, id("next"), next, title, &t("face.unda.next_tip"));
    let (fs, ps, ns) = (
        State::of(&fr, false),
        State::of(&pr, false),
        State::of(&nr, false),
    );
    with_brush(ui.painter(), |b| {
        for (xx, d, st) in [(x + 6.0, -1.0f32, ps), (x + w - 6.0, 1.0, ns)] {
            let c = if st.hovered { p.acc } else { ink };
            let pts = [
                (xx - 2.0 * d, y + h * 0.5 - 4.0),
                (xx + 2.0 * d, y + h * 0.5),
                (xx - 2.0 * d, y + h * 0.5 + 4.0),
            ]
            .map(|(a, z)| m.p(a, z));
            b.polyline(&pts, 1.6 * k, c);
        }
        b.rrect(field, h * 0.5 * k, Fill::Solid(ground));
        b.rrect_stroke(
            field,
            h * 0.5 * k,
            0.9 * k,
            if fs.hovered { p.acc } else { edge },
        );
        let room = w - 28.0 - 11.0 - 20.0;
        let wd = fitted(&ctx, s, m, sans(11.5, ink, true), Src::Str(word), room);
        put(
            b,
            s,
            m,
            wd,
            (x + 25.0, y + h * 0.5 + 4.0),
            room + 2.0,
            Align2::LEFT_CENTER,
            word,
        );
        let xx = x + w - 28.0;
        let pts = [
            (xx - 3.5, y + h * 0.5 - 1.5),
            (xx, y + h * 0.5 + 2.0),
            (xx + 3.5, y + h * 0.5 - 1.5),
        ]
        .map(|(a, z)| m.p(a, z));
        b.polyline(&pts, 1.5 * k, ink);
        if fs.focused {
            focus_ring(b, field, h * 0.5 * k, s);
        }
    });
    let learning = crate::controllers::stepped_inst(app, ui, cx.track, spec, key, &fr);
    hits.note(format!("{name}.menu"), field);
    hits.note(format!("{name}.prev"), prev);
    hits.note(format!("{name}.next"), next);
    hits.read(name, word.to_string());
    (
        Asked {
            prev: pr.clicked(),
            next: nr.clicked(),
            open: fr.clicked() && !learning,
        },
        field,
    )
}

// ---- the filter ----------------------------------------------------------------------------------

/// Filter 1 (the board's `filter_card`, x 220 … 620): its switch and type, its curve by the
/// DSP's own law with the newest voice's cutoff over it (drag: across the cutoff, up the
/// resonance, one undo step), and its five knobs; what moves the cutoff named by its chip.
pub(super) fn filter(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    cx: &Cx<'_>,
    hits: &mut Hits,
    spec: &NativeSpec,
) {
    use cantus_engine::inst::wavetable::tel;
    let ctx = ui.ctx().clone();
    let (s, m, p) = (cx.s, &cx.m, &cx.p);
    let k = m.k;
    let (x0, x1) = (220.0, 620.0);
    let on = spec.get("flt1.on") >= 0.5;
    let ti = spec.get("flt1.type").round().max(0.0) as usize;
    let types = super::super::names("unda.flt", model::FILTERS);
    let ty = FilterType::from_index(spec.get("flt1.type"));
    let (cut, res) = (spec.get("flt1.cutoff"), spec.get("flt1.res"));
    let title = tf("unda.filter_n", &[("n", &"1")]);
    with_brush(ui.painter(), |b| {
        plate(b, m, p, (x0, SY0, x1 - x0, SY1 - SY0), 8.0);
        head(
            b,
            &ctx,
            cx,
            (x0 + 42.0, SY0 + 18.0),
            p.label,
            None,
            Src::Str(&title),
        );
    });
    // Its switch.
    let sw = m.r(x0 + 8.0, SY0 + 5.0, 28.0, 17.0);
    let presp = press(
        ui,
        egui::Id::new(("unda-front-flt-on", cx.track.0)),
        sw,
        &title,
        &t("face.unda.filter_on_tip"),
    );
    let pst = State::of(&presp, on);
    with_brush(ui.painter(), |b| {
        pill(
            b,
            m,
            (x0 + 10.0, SY0 + 7.0),
            on,
            (p.acc, p.seg, p.rim, p.seg, p.rim),
            pst.hovered,
            p.acc,
        );
        if pst.focused {
            focus_ring(b, sw, 6.5 * k, s);
        }
    });
    let learning = crate::controllers::stepped_inst(app, ui, cx.track, spec, "flt1.on", &presp);
    if presp.clicked() && !learning {
        app.set_inst_value(cx.track, "flt1.on", if on { 0.0 } else { 1.0 }, false);
    }
    hits.note("flt1.on", sw);
    // Its type.
    let word = types.get(ti).cloned().unwrap_or_default();
    let (asked, anchor) = menu_field(
        app,
        ui,
        cx,
        hits,
        spec,
        (x1 - 184.0, SY0 + 4.0, 176.0),
        (&word, &t("unda.flt_type"), "flt1.type", "type"),
        false,
    );
    let id = egui::Id::new(("unda-front-flt-types", cx.track.0));
    let n = types.len();
    if asked.prev || asked.next {
        let i = if asked.prev {
            (ti + n - 1) % n
        } else {
            (ti + 1) % n
        };
        app.set_inst_value(cx.track, "flt1.type", i as f32, false);
    }
    if asked.open {
        super::super::parts::toggle_popup(ui, id);
    }
    let items = super::super::parts::radio_items(&types, ti);
    if let Some(i) = super::super::parts::popup(ui, id, anchor, s, &items) {
        app.set_inst_value(cx.track, "flt1.type", i as f32, false);
    }
    // Its curve.
    let (gx0, gx1, gy0, gy1) = (x0 + 8.0, x1 - 8.0, SY0 + 28.0, SY0 + 74.0);
    let gb = gy1 - 14.0;
    let xh = |hz: f32| gx0 + (hz / 20.0).ln() / 1000f32.ln() * (gx1 - gx0);
    let hz_of = |x: f32| 20.0 * 1000f32.powf(((x - gx0) / (gx1 - gx0)).clamp(0.0, 1.0));
    let mag = |c: f32, r: f32, hz: f32| magnitude_db(ty, c, r, hz, 96_000.0);
    let live_cut = (cx.sounding && on)
        .then(|| (cx.tele[tel::CUTOFF], cx.tele[tel::RES]))
        .filter(|(c, _)| *c > 0.0 && (c / cut - 1.0).abs() > 0.01);
    // The top of the plot: 0 dB 8 points under its edge, lower when a peak needs the room.
    let hs: Vec<f32> = (0..=200)
        .map(|i| 20.0 * 1000f32.powf(i as f32 / 200.0))
        .collect();
    let peak = hs
        .iter()
        .map(|h| mag(cut, res, *h))
        .chain(
            live_cut
                .iter()
                .flat_map(|(c, r)| hs.iter().map(move |h| mag(*c, *r, *h))),
        )
        .fold(0.0f32, f32::max);
    let span = (gb - gy0 - 8.0) / 30.0;
    let span = span.min((gb - gy0 - 3.0) / (30.0 + peak));
    let top = gb - 30.0 * span;
    let yd = move |d: f32| top - d.max(-30.0) * span;
    let plot = m.r(gx0, gy0, gx1 - gx0, gy1 - gy0);
    let (line_c, live_c) = if on {
        (p.cy, p.mg)
    } else {
        (p.gl_dim, p.gl_dim)
    };
    with_brush(ui.painter(), |b| {
        b.rrect(plot, 4.0 * k, Fill::Solid(p.gl));
        b.rrect_stroke(plot, 4.0 * k, k, p.gl_edge);
        for (hz, lab) in [(100.0, "100"), (1000.0, "1k"), (10000.0, "10k")] {
            line(b, m, (xh(hz), gy0 + 1.0), (xh(hz), gb), 1.0, p.gl_grid);
            put(
                b,
                s,
                m,
                mono(11.0, p.gl_dim),
                (xh(hz), gy1 - 3.5),
                30.0,
                Align2::CENTER_CENTER,
                lab,
            );
        }
        let curve: Vec<Pos2> = hs
            .iter()
            .filter(|h| mag(cut, res, **h) > -30.0)
            .map(|h| m.p(xh(*h), yd(mag(cut, res, *h))))
            .collect();
        if curve.len() > 1 {
            let base = m.p(0.0, gb).y;
            b.area(
                &curve,
                base,
                with_alpha(line_c, if on { 0.14 } else { 0.06 }),
            );
        }
        if let Some((lc, lr)) = live_cut {
            let ghost: Vec<Pos2> = hs
                .iter()
                .filter(|h| mag(lc, lr, **h) > -30.0)
                .map(|h| m.p(xh(*h), yd(mag(lc, lr, *h))))
                .collect();
            b.polyline(&ghost, 1.4 * k, live_c);
        }
        b.polyline(&curve, if on { 2.2 } else { 1.4 } * k, line_c);
        let hc = m.p(xh(cut), yd(mag(cut, res, cut)));
        b.circle(hc, 5.8 * k, Fill::Solid(p.gl));
        b.circle(hc, 4.6 * k, Fill::Solid(line_c));
    });
    let resp = ui.interact(
        plot,
        egui::Id::new(("unda-front-flt-drag", cx.track.0)),
        Sense::click_and_drag(),
    );
    if resp.dragged() {
        if let Some(pt) = resp.interact_pointer_pos() {
            let bx = (pt.x - m.p(0.0, 0.0).x) / k;
            let new_cut = hz_of(bx).clamp(16.0, 20_000.0);
            let new_res = (res - resp.drag_delta().y / plot.height()).clamp(0.0, 1.0);
            super::super::set_values(
                app,
                cx.track,
                "flt1.drag",
                &[("flt1.cutoff", new_cut), ("flt1.res", new_res)],
            );
        }
    }
    if resp.drag_stopped() {
        app.end_gesture();
    }
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::Crosshair);
    }
    super::super::parts::display_hint(ui, &resp, "unda.filter_tip", "");
    hits.note("handle.filter", plot);
    // Its knobs: Cutoff wider when a chip names what moves it.
    let cv = turn(spec, "flt1.cutoff", cut);
    let moves = movers(spec, p, "flt1.cutoff", cv);
    let arcs: Vec<(f32, f32, Color32)> = moves.iter().map(|mv| (mv.lo, mv.hi, mv.hue)).collect();
    let live = live_cut.map(|(c, _)| turn(spec, "flt1.cutoff", c));
    let w0 = if moves.is_empty() { 80.0 } else { 122.0 };
    let step = (x1 - x0 - w0) / 4.0;
    let cxs = [
        if moves.is_empty() {
            x0 + 40.0
        } else {
            x0 + 41.0
        },
        x0 + w0 + 0.5 * step,
        x0 + w0 + 1.5 * step,
        x0 + w0 + 2.5 * step,
        x0 + w0 + 3.5 * step,
    ];
    let mix_fmt = |v: f32, b: &mut String| {
        use std::fmt::Write as _;
        let _ = write!(b, "{:.0} %", v * 100.0);
    };
    let room = step - 6.0;
    strip_cell(
        app,
        ui,
        cx,
        hits,
        spec,
        "flt1.cutoff",
        cxs[0],
        (None, 76.0),
        &arcs,
        live,
        None,
    );
    strip_cell(
        app,
        ui,
        cx,
        hits,
        spec,
        "flt1.res",
        cxs[1],
        (None, room),
        &[],
        None,
        None,
    );
    strip_cell(
        app,
        ui,
        cx,
        hits,
        spec,
        "flt1.drive",
        cxs[2],
        (None, room),
        &[],
        None,
        None,
    );
    strip_cell(
        app,
        ui,
        cx,
        hits,
        spec,
        "flt1.key",
        cxs[3],
        (Some("face.unda.keytrack"), room),
        &[],
        None,
        None,
    );
    strip_cell(
        app,
        ui,
        cx,
        hits,
        spec,
        "flt1.mix",
        cxs[4],
        (None, room),
        &[],
        None,
        Some(&mix_fmt),
    );
    if let Some(mv) = moves.first() {
        let amount = depth_text(mv);
        with_brush(ui.painter(), |b| {
            tag_chip(b, &ctx, cx, (x0 + 75.0, SY0 + 106.0), &mv.tag, mv.hue, None);
            put(
                b,
                s,
                m,
                sans(11.0, p.dim, false),
                (x0 + 77.0, SY0 + 137.0),
                46.0,
                Align2::LEFT_CENTER,
                &amount,
            );
        });
        hits.read(
            "mover.flt1.cutoff",
            format!(
                "{} {}",
                crate::views::inst::frame::source_label(&mv.tag),
                amount.replace('\u{a0}', " ")
            ),
        );
    }
}

// ---- the amplifier's envelope ----------------------------------------------------------------------

/// The envelope's curve law (`unda_mod::Curve`): (e^kx − 1)/(e^k − 1), k = 6c.
fn shape(c: f32, x: f32) -> f32 {
    let kk = 6.0 * c;
    if kk.abs() < 1e-4 {
        x
    } else {
        ((kk * x).exp() - 1.0) / (kk.exp() - 1.0)
    }
}

/// The amplifier's envelope (the board's `env_card`, x 628 … 1028): its shape by the DSP's
/// curve law with its corners A, D·S and R to drag (one undo step), the time shown, the
/// newest voice's level now in a lane at its left edge; its five knobs.
pub(super) fn envelope(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    cx: &Cx<'_>,
    face: &mut Face,
    spec: &NativeSpec,
) {
    use cantus_engine::inst::wavetable::tel;
    let ctx = ui.ctx().clone();
    let (s, m, p) = (cx.s, &cx.m, &cx.p);
    let k = m.k;
    let (x0, x1) = (628.0, 1028.0);
    let g = |f: &str| spec.get(&format!("env1.{f}"));
    let (dl, a, hd, d, sus, r) = (g("delay"), g("a"), g("h"), g("d"), g("s"), g("r"));
    let (t_a, t_h) = (dl + a, dl + a + hd);
    let t_d = t_h + d;
    let hold = 0.25 * t_d.max(0.05).max(r * 0.5);
    let t_s = t_d + hold;
    let span = (t_s + r).max(1e-3);
    let mut span_txt = String::new();
    crate::views::inst::write_readout(span, "s", &mut span_txt);
    let shown = tf("face.unda.shown", &[("s", &span_txt)]);
    with_brush(ui.painter(), |b| {
        plate(b, m, p, (x0, SY0, x1 - x0, SY1 - SY0), 8.0);
        let room = x1
            - 10.0
            - (x0 + 21.0)
            - tw(&ctx, s, m, &sans(11.0, p.dim, false), Src::Str(&shown))
            - 12.0;
        let word = t("unda.amp_env");
        let wd = fitted(&ctx, s, m, head_words(11.5, p.label), Src::Str(&word), room);
        b.rrect(
            m.r(x0 + 12.0, SY0 + 8.0, 3.0, 12.0),
            1.5 * k,
            Fill::Solid(p.acc),
        );
        put(
            b,
            s,
            m,
            wd,
            (x0 + 21.0, SY0 + 18.0),
            room + 4.0,
            Align2::LEFT_CENTER,
            &word,
        );
        put(
            b,
            s,
            m,
            sans(11.0, p.dim, false),
            (x1 - 10.0, SY0 + 18.0),
            120.0,
            Align2::RIGHT_CENTER,
            &nb(&shown),
        );
    });
    face.hits.read("shown", shown);
    let (gx0, gx1, gy0, gy1) = (x0 + 8.0, x1 - 8.0, SY0 + 28.0, SY0 + 74.0);
    let lane = 40.0;
    let xt = |tt: f32| gx0 + lane + 14.0 + tt / span * (gx1 - gx0 - lane - 22.0);
    let yl = |v: f32| gy1 - 4.0 - v * (gy1 - gy0 - 11.0);
    let (ac, dc, rc) = (g("ac"), g("dc"), g("rc"));
    let mut pts: Vec<(f32, f32)> = vec![(xt(0.0), yl(0.0)), (xt(dl), yl(0.0))];
    for i in 1..=24 {
        let x = i as f32 / 24.0;
        pts.push((xt(dl + a * x), yl(shape(ac, x))));
    }
    pts.push((xt(t_h), yl(1.0)));
    for i in 1..=30 {
        let x = i as f32 / 30.0;
        pts.push((xt(t_h + d * x), yl(1.0 + (sus - 1.0) * shape(dc, x))));
    }
    pts.push((xt(t_s), yl(sus)));
    for i in 1..=40 {
        let x = i as f32 / 40.0;
        pts.push((xt(t_s + r * x), yl(sus * (1.0 - shape(rc, x)))));
    }
    let corners = [(t_a, 1.0, "A"), (t_d, sus, "D\u{b7}S"), (span, 0.0, "R")];
    let plot = m.r(gx0, gy0, gx1 - gx0, gy1 - gy0);
    let level = cx.sounding.then(|| cx.tele[tel::ENV].clamp(0.0, 1.0));
    with_brush(ui.painter(), |b| {
        b.rrect(plot, 4.0 * k, Fill::Solid(p.gl));
        b.rrect_stroke(plot, 4.0 * k, k, p.gl_edge);
        let q: Vec<Pos2> = pts.iter().map(|(x, y)| m.p(*x, *y)).collect();
        b.area(&q, m.p(0.0, yl(0.0)).y, with_alpha(p.cy, 0.14));
        b.polyline(&q, 2.2 * k, p.cy);
        for (tt, v, name) in corners {
            let (x, y) = (xt(tt), yl(v));
            b.circle(m.p(x, y), 5.8 * k, Fill::Solid(p.gl));
            b.circle(m.p(x, y), 4.6 * k, Fill::Solid(p.cy));
            let wd = sans(11.0, p.gl_ink, true);
            let (at, align) = if name == "A" && x < gx0 + lane + 40.0 {
                ((x - 6.0, y + 13.0), Align2::RIGHT_CENTER)
            } else if name == "R" {
                ((x + 3.0, y - 9.0), Align2::RIGHT_CENTER)
            } else if v < 0.4 {
                ((x, y - 9.0), Align2::CENTER_CENTER)
            } else if name == "A" {
                ((x + 8.0, y + 17.0), Align2::LEFT_CENTER)
            } else {
                ((x, y + 18.0), Align2::CENTER_CENTER)
            };
            put(b, s, m, wd, at, 30.0, align, name);
        }
        line(
            b,
            m,
            (gx0 + lane, gy0 + 1.0),
            (gx0 + lane, gy1 - 1.0),
            1.0,
            p.gl_grid,
        );
        if let Some(lv) = level {
            let ym = yl(lv);
            line(b, m, (gx0 + 1.0, ym), (gx0 + lane, ym), 2.4, p.mg);
            let txt = format!("{:.0}\u{a0}%", lv * 100.0);
            let ty = if ym < (gy0 + gy1) * 0.5 {
                ym + 13.0
            } else {
                ym - 5.0
            };
            put(
                b,
                s,
                m,
                sans(11.0, p.mg, true),
                (gx0 + lane * 0.5, ty),
                lane,
                Align2::CENTER_CENTER,
                &txt,
            );
        }
    });
    if let Some(lv) = level {
        face.hits.read("env.now", format!("{:.0} %", lv * 100.0));
    }
    // Drag the nearest corner.
    let resp = ui.interact(
        plot,
        egui::Id::new(("unda-front-env", cx.track.0)),
        Sense::click_and_drag(),
    );
    if resp.drag_started() {
        if let Some(pt) = resp.interact_pointer_pos() {
            face.corner = (0..3).min_by(|i, j| {
                let d = |c: usize| m.p(xt(corners[c].0), yl(corners[c].1)).distance(pt);
                d(*i)
                    .partial_cmp(&d(*j))
                    .unwrap_or(std::cmp::Ordering::Equal)
            });
        }
    }
    if resp.dragged() {
        let secs_per_pt = span / (gx1 - gx0 - lane - 22.0);
        let dx = resp.drag_delta().x / k * secs_per_pt;
        let dy = resp.drag_delta().y / k / (gy1 - gy0 - 11.0);
        let set = |app: &mut CantusApp, v: &[(&str, f32)]| {
            super::super::set_values(app, cx.track, "env0", v)
        };
        match face.corner {
            Some(0) => set(app, &[("env1.a", (a + dx).clamp(0.0005, 20.0))]),
            Some(1) => set(
                app,
                &[
                    ("env1.d", (d + dx).clamp(0.001, 30.0)),
                    ("env1.s", (sus - dy).clamp(0.0, 1.0)),
                ],
            ),
            Some(_) => set(app, &[("env1.r", (r + dx).clamp(0.001, 30.0))]),
            None => {}
        }
    }
    if resp.drag_stopped() {
        face.corner = None;
        app.end_gesture();
    }
    super::super::parts::display_hint(ui, &resp, "unda.env_tip", "");
    face.hits.note("handle.env", plot);
    for (i, key) in ["env1.a", "env1.d", "env1.s", "env1.r", "voice.vel"]
        .iter()
        .enumerate()
    {
        let x = x0 + (i as f32 + 0.5) * 80.0;
        strip_cell(
            app,
            ui,
            cx,
            &mut face.hits,
            spec,
            key,
            x,
            (None, 74.0),
            &[],
            None,
            None,
        );
    }
}
