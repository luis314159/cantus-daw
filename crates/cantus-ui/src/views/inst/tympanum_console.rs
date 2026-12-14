//! The new face's console (round 49): one low band under the stage with the kit's three
//! groups — *Feel*, the *Hi-hat pedal* and the *Kit* — in the classic cards' own controls
//! (same keys, same ids, same gestures), laid in lines.

use super::cards::{self, Num};
use super::iu::{self, words};
use super::{face, Look};
use crate::app::CantusApp;
use crate::i18n::{t, tf};
use crate::kit::knob::KnobSize;
use crate::kit::text::Role;
use crate::kit::{prose, with_brush, Fill, State, Style};
use crate::views::mixer::look::{Pal, W};
use cantus_core::inst::tympanum_kit::KitDef;
use cantus_core::{NativeSpec, TrackId};
use egui::{pos2, vec2, Align2, Rect};

/// The first two groups' ends, as shares of the console.
const FEEL_END: f32 = 0.377;
const PEDAL_END: f32 = 0.789;
/// The room a value takes beside its slider, at 100 %.
const VALUE_W: f32 = 48.0;

/// The console in `r`.
#[allow(clippy::too_many_arguments)]
pub fn show(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    track: TrackId,
    spec: &NativeSpec,
    def: &KitDef,
    s: &Style,
    r: Rect,
    lk: &mut Look,
) {
    let p = Pal::of(s);
    let d1 = r.left() + r.width() * FEEL_END;
    let d2 = r.left() + r.width() * PEDAL_END;
    with_brush(ui.painter(), |b| {
        crate::kit::text::probe::card(r, b.clip);
        b.rect(r, Fill::Solid(s.t.panel));
        b.rect(
            Rect::from_min_size(r.min, vec2(r.width(), s.s(1.5))),
            Fill::Solid(face::brass_dim(s)),
        );
        for x in [d1, d2] {
            b.vline(
                b.snap(x),
                r.top() + s.s(12.0),
                r.bottom() - s.s(11.0),
                b.px(),
                p.line,
            );
        }
    });
    feel(app, ui, track, spec, s, r, d1);
    pedal(app, ui, track, spec, def, s, Rect::from_min_max(pos2(d1, r.top()), pos2(d2, r.bottom())), lk);
    kit(app, ui, track, spec, s, Rect::from_min_max(pos2(d2, r.top()), r.max));
}

/// A group's head in `r`'s left: its name over its note. Returns its width.
fn head(ui: &egui::Ui, s: &Style, r: Rect, title: &str, note: &str) -> f32 {
    let p = Pal::of(s);
    let tw = iu::width(ui, s, title, 15.0, W::SemiBold);
    let nw = iu::width(ui, s, note, 10.5, W::Regular);
    let w = tw.max(nw) + s.s(2.0);
    with_brush(ui.painter(), |b| {
        let x = r.left() + s.s(14.0);
        let tr = Rect::from_min_size(pos2(x, r.top() + s.s(14.0)), vec2(w, s.s(20.0)));
        words(
            b,
            s,
            title,
            tr,
            Align2::LEFT_CENTER,
            15.0,
            W::SemiBold,
            p.ink1,
        );
        let nr = Rect::from_min_size(pos2(x, r.top() + s.s(34.0)), vec2(w, s.s(16.0)));
        words(
            b,
            s,
            note,
            nr,
            Align2::LEFT_CENTER,
            10.5,
            W::Regular,
            p.ink3,
        );
    });
    w + s.s(14.0)
}

/// The width a switch and its words take, the words over two lines when they ask more than
/// `most`.
fn switch_width(ui: &egui::Ui, s: &Style, label: &str, most: f32) -> f32 {
    let text = iu::width(ui, s, label, 11.5, W::Regular) + s.s(2.0);
    text.min(most).max(s.s(80.0)) + s.s(33.0)
}

/// A switch with its words at its right, in `r`.
#[allow(clippy::too_many_arguments)]
fn switch(
    app: &mut CantusApp,
    ui: &egui::Ui,
    track: TrackId,
    spec: &NativeSpec,
    s: &Style,
    r: Rect,
    key: &str,
    label: &str,
    tip: &'static str,
) {
    let p = Pal::of(s);
    let (resp, on) = cards::switch_input(
        app,
        ui,
        track,
        spec,
        r,
        key,
        true,
        tip,
        (0.0, 1.0),
        false,
    );
    with_brush(ui.painter(), |b| {
        let right = r.left() + s.s(26.0);
        crate::views::inspector::look::switch(
            b,
            s,
            right,
            r.center().y,
            on,
            State::of(&resp, on),
        );
        let tr = Rect::from_min_max(pos2(right + s.s(7.0), r.top()), r.max);
        if iu::width(ui, s, label, 11.5, W::Regular) <= tr.width() {
            words(
                b,
                s,
                label,
                tr,
                Align2::LEFT_CENTER,
                11.5,
                W::Regular,
                p.ink1,
            );
        } else {
            let k = s.tk();
            let lines = prose::wrap(ui.ctx(), label, Role::Label, k, tr.width());
            let box_ = Rect::from_min_size(
                pos2(tr.left(), tr.center().y - lines.height() * 0.5),
                vec2(tr.width(), lines.height()),
            );
            let _ = prose::paint(b, box_, &lines, Role::Label, k, p.ink1, Align2::LEFT_TOP);
        }
    });
}

/// A slider on one line: its name, the slider from `x0` to `x1`, its value ending at `end`.
#[allow(clippy::too_many_arguments)]
fn line(
    app: &mut CantusApp,
    ui: &egui::Ui,
    track: TrackId,
    spec: &NativeSpec,
    s: &Style,
    (left, x0, x1, end): (f32, f32, f32, f32),
    cy: f32,
    key: &str,
    label: &str,
    num: Num,
) {
    let p = Pal::of(s);
    let hit = Rect::from_min_max(pos2(left, cy - s.s(11.0)), pos2(end, cy + s.s(11.0)));
    let bar = Rect::from_min_max(pos2(x0, cy - s.s(1.5)), pos2(x1, cy + s.s(1.5)));
    let (resp, pos, n, u) =
        cards::bar_input(app, ui, track, spec, (hit, bar), key, label, num);
    with_brush(ui.painter(), |b| {
        let lr = Rect::from_min_max(hit.min, pos2(x0 - s.s(8.0), hit.bottom()));
        words(
            b,
            s,
            label,
            lr,
            Align2::LEFT_CENTER,
            11.5,
            W::Regular,
            p.ink2,
        );
        slider(b, s, bar, pos, resp.hovered() || resp.dragged());
        let vr = Rect::from_min_max(pos2(x1 + s.s(4.0), hit.top()), pos2(end, hit.bottom()));
        cards::value_words(b, s, &p, vr, &n, &u, Align2::RIGHT_CENTER);
    });
}

/// The face's slider: a slim track, its brass fill, its thumb.
fn slider(b: &mut crate::kit::Brush, s: &Style, bar: Rect, pos: f32, hot: bool) {
    let p = Pal::of(s);
    b.rrect(b.snap_rect(bar), s.s(1.5), Fill::Solid(p.bar_track));
    let at = bar.left() + bar.width() * pos;
    let fill = Rect::from_min_max(bar.min, pos2(at, bar.bottom()));
    b.rrect(b.snap_rect(fill), s.s(1.5), Fill::Solid(p.accent));
    let c = pos2(at, bar.center().y);
    let rad = s.s(if hot { 6.0 } else { 5.5 });
    b.circle(c, rad, Fill::Solid(s.t.device_ground));
    b.circle(c, rad - s.s(1.5), Fill::Solid(p.ink1));
}

fn feel(
    app: &mut CantusApp,
    ui: &egui::Ui,
    track: TrackId,
    spec: &NativeSpec,
    s: &Style,
    r: Rect,
    end: f32,
) {
    let hw = head(ui, s, r, &t("tympanum.feel"), &t("tympanum.feel_note"));
    let timing = t("tympanum.timing");
    let strength = t("tympanum.strength");
    let never = t("tympanum.never_twice");
    let left = r.left() + hw + s.s(16.0);
    let lw = iu::width(ui, s, &timing, 11.5, W::Regular)
        .max(iu::width(ui, s, &strength, 11.5, W::Regular));
    let x0 = left + lw + s.s(14.0);
    // The switch takes what the sliders (at least 44 of travel) leave it.
    let most = end - s.s(10.0) - (x0 + s.s(44.0 + VALUE_W + 14.0)) - s.s(33.0);
    let nw = switch_width(ui, s, &never, most);
    let nx = end - s.s(8.0) - nw;
    let vr = nx - s.s(12.0);
    let x1 = (vr - s.s(VALUE_W)).max(x0 + s.s(30.0));
    let at = (left, x0, x1, vr);
    line(
        app,
        ui,
        track,
        spec,
        s,
        at,
        r.top() + s.s(21.0),
        "timing",
        &timing,
        Num::new(0.0, 20.0, 4.0, "ms"),
    );
    line(
        app,
        ui,
        track,
        spec,
        s,
        at,
        r.top() + s.s(45.0),
        "humanize",
        &strength,
        Num::new(0.0, 1.0, 0.06, "%").pct().pm(),
    );
    let sw = Rect::from_min_size(pos2(nx, r.top() + s.s(18.0)), vec2(nw, s.s(32.0)));
    switch(
        app,
        ui,
        track,
        spec,
        s,
        sw,
        "vary",
        &never,
        "tympanum.never_twice_tip",
    );
}

#[allow(clippy::too_many_arguments)]
fn pedal(
    app: &mut CantusApp,
    ui: &egui::Ui,
    track: TrackId,
    spec: &NativeSpec,
    def: &KitDef,
    s: &Style,
    r: Rect,
    lk: &mut Look,
) {
    let p = Pal::of(s);
    let cc = spec.get("hat.cc").round() as u32;
    let hw = head(
        ui,
        s,
        r,
        &t("tympanum.pedal"),
        &tf("tympanum.pedal_note", &[("cc", &cc)]),
    );
    let x = r.left() + hw + s.s(14.0);
    // The four openings, each as wide as the widest word asks.
    let pill = cards::STOPS
        .iter()
        .map(|(_, l)| iu::width(ui, s, &t(l), 11.0, W::SemiBold) + s.s(10.0))
        .fold(s.s(44.0), f32::max);
    let block = pill * 4.0 + s.s(12.0);
    let chick = t("tympanum.foot_chick");
    let most = r.right() - s.s(8.0) - (x + block + s.s(10.0)) - s.s(33.0);
    let cw = switch_width(ui, s, &chick, most);
    // The openness: its name, the hat's opening drawn, its share.
    let open = cards::openness(def, lk.last_key);
    let pct = format!("{:.0}", open * 100.0);
    let name = t("tympanum.openness");
    let row = Rect::from_min_size(pos2(x, r.top() + s.s(10.0)), vec2(block, s.s(20.0)));
    with_brush(ui.painter(), |b| {
        words(
            b,
            s,
            &name,
            row,
            Align2::LEFT_CENTER,
            11.5,
            W::Regular,
            p.ink2,
        );
        cards::value_words(b, s, &p, row, &pct, "%", Align2::RIGHT_CENTER);
        let x0 = x + iu::width(ui, s, &name, 11.5, W::Regular) + s.s(12.0);
        let x1 = row.right() - s.s(VALUE_W - 6.0);
        if x1 > x0 + s.s(20.0) {
            let bar = Rect::from_min_max(
                pos2(x0, row.center().y - s.s(1.5)),
                pos2(x1, row.center().y + s.s(1.5)),
            );
            slider(b, s, bar, open, false);
        }
    });
    for i in 0..cards::STOPS.len() {
        let cell = Rect::from_min_size(
            pos2(x + (pill + s.s(4.0)) * i as f32, r.top() + s.s(37.0)),
            vec2(pill, s.s(21.0)),
        );
        let (resp, word, now) = cards::stop_input(app, ui, track, def, cell, i, open, lk);
        with_brush(ui.painter(), |b| {
            let p = Pal::of(s);
            let ground = if resp.hovered() || now {
                crate::kit::color::mix(p.raised, p.ink1, 0.08)
            } else {
                p.raised
            };
            b.rrect(b.snap_rect(cell), cell.height() * 0.5, Fill::Solid(ground));
            if now {
                b.rrect_stroke(
                    b.snap_rect(cell),
                    cell.height() * 0.5,
                    s.s(1.2),
                    p.accent,
                );
            }
            words(
                b,
                s,
                &word,
                cell,
                Align2::CENTER_CENTER,
                11.0,
                W::SemiBold,
                p.ink1,
            );
        });
    }
    let sw = Rect::from_min_size(
        pos2(r.right() - s.s(8.0) - cw, r.top() + s.s(18.0)),
        vec2(cw, s.s(32.0)),
    );
    switch(
        app,
        ui,
        track,
        spec,
        s,
        sw,
        "hat.chick",
        &chick,
        "tympanum.foot_chick_tip",
    );
}

fn kit(
    app: &mut CantusApp,
    ui: &egui::Ui,
    track: TrackId,
    spec: &NativeSpec,
    s: &Style,
    r: Rect,
) {
    let hw = head(
        ui,
        s,
        r,
        &t("tympanum.kit_card"),
        &t("tympanum.kit_card_note"),
    );
    let x0 = r.left() + hw + s.s(8.0);
    let cw = (r.right() - s.s(8.0) - x0) / 3.0;
    let knobs = [
        (
            "tune",
            "tympanum.kit_tune",
            Num::new(-12.0, 12.0, 0.0, "st").signed(),
        ),
        (
            "ring",
            "tympanum.kit_ring",
            Num::new(0.0, 2.0, 1.0, "%").factor(),
        ),
        (
            "gain",
            "tympanum.kit_level",
            Num::new(-24.0, 12.0, 0.0, "dB"),
        ),
    ];
    for (i, (key, label, num)) in knobs.into_iter().enumerate() {
        let cell = Rect::from_min_size(
            pos2(x0 + cw * i as f32, r.top() + s.s(3.0)),
            vec2(cw, s.s(63.0)),
        );
        cards::knob_at(
            app,
            ui,
            track,
            spec,
            s,
            cell,
            key,
            &t(label),
            num,
            (31.0, 14.0),
            KnobSize::S,
        );
    }
}
