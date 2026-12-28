//! The new face's console (round 49): one low band under the stage with the kit's three
//! groups — *Feel*, the *Hi-hat pedal* and the *Kit* — in the classic cards' own controls
//! (same keys, same ids, same gestures), laid in lines.
//!
//! r51 faces8 (the polished board, `docs/round51/faces8/tympanum-A*`): the band 10 taller;
//! the groups laid one after another as wide as their words, the Kit's knobs sharing what is
//! left; sliders with a 4-pt track, a 14-pt thumb and their value in a well at their end;
//! real switches with their words on two lines; the Kit's knobs 41 across with their values
//! in wells under them. Every word 11 pt or more.

use super::cards::{self, Num};
use super::face_parts::{self as fp, Bound, Place};
use super::iu;
use super::{face, Look};
use crate::app::CantusApp;
use crate::i18n::{t, tf};
use crate::kit::{with_brush, Fill, State, Style};
use crate::views::mixer::look::{say, Pal, W};
use cantus_core::inst::tympanum_kit::KitDef;
use cantus_core::{NativeSpec, TrackId};
use egui::{pos2, vec2, Align2, Rect};

/// The two rows' baselines under the console's top, at 100 %.
const ROW1: f32 = 25.0;
const ROW2: f32 = 52.0;
/// A slider's value well, at 100 %: its width and height.
const WELL_W: f32 = 46.0;
const WELL_H: f32 = 18.0;
/// The sliders' lengths (Feel's, the pedal's) and the least they shrink to, at 100 %.
const FEEL_SLIDER: f32 = 92.0;
const PEDAL_SLIDER: f32 = 96.0;
const LEAST_SLIDER: f32 = 56.0;
/// The words' size on the console, at 100 %.
const WORDS: f32 = 11.5;
/// r51 faces8 reading pass — the console's content 16 from both its sides.
const EDGE: f32 = 16.0;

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
    let cc = spec.get("hat.cc").round() as u32;
    let feel = Head::of(ui, s, t("tympanum.feel"), t("tympanum.feel_note"));
    let pedal = Head::of(
        ui,
        s,
        t("tympanum.pedal"),
        tf("tympanum.pedal_note", &[("cc", &cc)]),
    );
    let kit = Head::of(ui, s, t("tympanum.kit_card"), t("tympanum.kit_card_note"));
    let timing = t("tympanum.timing");
    let strength = t("tympanum.strength");
    let openness = t("tympanum.openness");
    let never = fp::two_lines(ui, s, &t("tympanum.never_twice"), WORDS);
    let chick = fp::two_lines(ui, s, &t("tympanum.foot_chick"), WORDS);
    let ww = |w: &str| iu::width(ui, s, w, WORDS, W::Regular);
    let feel_label = ww(&timing).max(ww(&strength));
    let open_label = ww(&openness);
    let knobs = kit_knobs();
    // r51 faces8 reading pass: each cell as wide as its name and its longest value
    // («−24.0 dB», «+12.0 st»), at least 52, names and wells 6 apart.
    let parts: Vec<(f32, f32)> = knobs
        .iter()
        .map(|(_, label, num)| {
            (
                ww(&t(label)),
                fp::widest(ui.ctx(), s, num, WORDS) + s.s(4.0),
            )
        })
        .collect();
    let needs = fp::cell_widths(&parts, s.s(52.0), s.s(6.0));
    // Everything but the sliders, left to right; the sliders shrink (to 56) before the Kit's
    // knobs would lack their room.
    let fixed = s.s(EDGE)
        + feel.w
        + s.s(14.0)
        + feel_label
        + s.s(10.0 + 8.0 + WELL_W + 16.0 + 38.0)
        + never.2
        + s.s(14.0 + 14.0)
        + pedal.w
        + s.s(14.0)
        + open_label
        + s.s(10.0 + 8.0 + WELL_W + 16.0 + 38.0)
        + chick.2
        + s.s(14.0 + 14.0)
        + kit.w
        + s.s(14.0)
        + needs.iter().sum::<f32>()
        + s.s(EDGE);
    let spare = r.width() - fixed - s.s(FEEL_SLIDER + PEDAL_SLIDER);
    let cut = (-spare).max(0.0) * 0.5;
    let feel_slider = (s.s(FEEL_SLIDER) - cut).max(s.s(LEAST_SLIDER));
    let pedal_slider = (s.s(PEDAL_SLIDER) - cut).max(s.s(LEAST_SLIDER));

    with_brush(ui.painter(), |b| {
        crate::kit::text::probe::card(r, b.clip);
        b.rect(r, Fill::Solid(s.t.panel));
        b.rect(
            Rect::from_min_size(r.min, vec2(r.width(), s.s(1.5))),
            Fill::Solid(face::brass_dim(s)),
        );
    });
    ui.ctx()
        .data_mut(|d| d.insert_temp(face::console_id(track), r));
    let top = r.top();
    let divider = |ui: &egui::Ui, x: f32| {
        with_brush(ui.painter(), |b| {
            b.vline(b.snap(x), top + s.s(12.0), top + s.s(66.0), b.px(), p.line);
        });
    };

    // Feel: Timing and Strength, then *Never the same hit twice*.
    let mut x = r.left() + s.s(EDGE);
    let lx = feel.paint(ui, s, x, top);
    let sx = lx + feel_label + s.s(10.0);
    for (row, key, label, num) in [
        (ROW1, "timing", &timing, Num::new(0.0, 20.0, 4.0, "ms")),
        (
            ROW2,
            "humanize",
            &strength,
            Num::new(0.0, 1.0, 0.06, "%").pct().pm(),
        ),
    ] {
        line(
            app,
            ui,
            track,
            spec,
            s,
            (lx, sx, sx + feel_slider),
            top + s.s(row),
            key,
            label,
            num,
        );
    }
    x = sx + feel_slider + s.s(8.0 + WELL_W + 16.0);
    x = toggle(
        app,
        ui,
        track,
        spec,
        s,
        (x, top),
        "vary",
        &never,
        "tympanum.never_twice_tip",
    ) + s.s(14.0);
    divider(ui, x);
    x += s.s(14.0);

    // The hi-hat pedal: the openness, the four openings, the foot's chick.
    let lx = pedal.paint(ui, s, x, top);
    let sx = lx + open_label + s.s(10.0);
    let kx1 = sx + pedal_slider + s.s(8.0 + WELL_W);
    pedal_row(
        app,
        ui,
        track,
        def,
        s,
        (lx, sx, sx + pedal_slider, kx1),
        top,
        &openness,
        lk,
    );
    x = toggle(
        app,
        ui,
        track,
        spec,
        s,
        (kx1 + s.s(16.0), top),
        "hat.chick",
        &chick,
        "tympanum.foot_chick_tip",
    ) + s.s(14.0);
    divider(ui, x);
    x += s.s(14.0);

    // The Kit: every piece's tune, ring and level.
    let lx = kit.paint(ui, s, x, top);
    let right = r.right() - s.s(EDGE);
    let extra = ((right - lx - needs.iter().sum::<f32>()) / 3.0).max(0.0);
    let mut cx = lx;
    for ((key, label, num), (need, (_, well))) in knobs.into_iter().zip(needs.iter().zip(&parts)) {
        let cw = need + extra;
        let mid = cx + cw * 0.5;
        // The stack (r51 faces8 fix, the coordinator's ruling): the name's caps 8 under the
        // console's gold line (baseline KIT_NAME), the knob's track 7 under that baseline
        // (the default's notch clear of the name's ink, as the display checker wants), its
        // foot, where the track opens, 2.25 over the well, and the well's foot 8 or more
        // over the console's (`the_kit_stack_breathes`).
        let (name_y, c_y, well_y) = kit_stack();
        let c = pos2(mid, top + s.s(c_y));
        let well_w = (well + extra).min(s.s(56.0).max(*well));
        let name = t(label);
        fp::knob(
            app,
            ui,
            track,
            spec,
            s,
            Bound {
                key,
                label: &name,
                num,
            },
            Place {
                name: Rect::from_center_size(
                    pos2(mid, top + s.s(name_y) - WORDS * 0.36 * s.k),
                    vec2(cw, s.s(16.0)),
                ),
                c,
                across: s.s(fp::KIT_KNOB),
                well: Rect::from_min_size(
                    pos2(mid - well_w * 0.5, top + s.s(well_y)),
                    vec2(well_w, s.s(KIT_WELL_H)),
                ),
                size: WORDS,
            },
        );
        cx += cw;
    }
}

/// The Kit knobs' name baseline, their centre and their well's top under the console's top,
/// at 100 %: the name's caps (about 7.5 of the 11.5-pt words) 8 under the top, the track 7
/// under the baseline, the knob's foot 2.25 over the well.
fn kit_stack() -> (f32, f32, f32) {
    let name = 8.0 + KIT_CAPS;
    let knob_top = name + 7.0;
    let c = knob_top + fp::KIT_KNOB * 0.5;
    let well = knob_top + fp::KIT_KNOB - 2.25;
    (name, c, well)
}

/// The Kit knobs' value well's height, and the name's cap height (11.5-pt words), at 100 %.
const KIT_WELL_H: f32 = 16.0;
const KIT_CAPS: f32 = 7.5;

/// The Kit group's three knobs: key, name, range.
fn kit_knobs() -> [(&'static str, &'static str, Num); 3] {
    [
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
    ]
}

/// A group's head: its name (SemiBold 15, ink 1) over its note (Regular 11, ink 3).
struct Head {
    title: String,
    note: String,
    w: f32,
}

impl Head {
    fn of(ui: &egui::Ui, s: &Style, title: String, note: String) -> Head {
        let w = iu::width(ui, s, &title, 15.0, W::SemiBold).max(iu::width(
            ui,
            s,
            &note,
            11.0,
            W::Regular,
        ));
        Head { title, note, w }
    }

    /// Paint it from `x` (the name's baseline 32 under the console's top, the note's 49);
    /// where what follows it starts.
    fn paint(&self, ui: &egui::Ui, s: &Style, x: f32, top: f32) -> f32 {
        let p = Pal::of(s);
        let room = self.w + s.s(4.0);
        with_brush(ui.painter(), |b| {
            say(
                b,
                s,
                &self.title,
                x,
                top + s.s(32.0),
                Align2::LEFT_CENTER,
                room,
                15.0,
                W::SemiBold,
                p.ink1,
            );
            say(
                b,
                s,
                &self.note,
                x,
                top + s.s(49.0),
                Align2::LEFT_CENTER,
                room,
                11.0,
                W::Regular,
                p.ink3,
            );
        });
        x + self.w + s.s(14.0)
    }
}

/// A slider on one line: its name from `left` on the baseline `base`, the slider from `x0`
/// to `x1` (4 over the baseline), its value in a well 8 after it; a drag along the row moves
/// it, one undo step a drag.
#[allow(clippy::too_many_arguments)]
fn line(
    app: &mut CantusApp,
    ui: &egui::Ui,
    track: TrackId,
    spec: &NativeSpec,
    s: &Style,
    (left, x0, x1): (f32, f32, f32),
    base: f32,
    key: &str,
    label: &str,
    num: Num,
) {
    let p = Pal::of(s);
    let cy = base - s.s(4.0);
    let well = Rect::from_min_size(
        pos2(x1 + s.s(8.0), base - s.s(13.0)),
        vec2(s.s(WELL_W), s.s(WELL_H)),
    );
    let hit = Rect::from_min_max(
        pos2(left, cy - s.s(11.0)),
        pos2(well.right(), cy + s.s(11.0)),
    );
    let room = x0 - left;
    let (x0, x1) = fp::travel(s, x0, x1);
    let bar = Rect::from_min_max(pos2(x0, cy - s.s(2.0)), pos2(x1, cy + s.s(2.0)));
    let (resp, pos, n, u) = cards::bar_input(app, ui, track, spec, (hit, bar), key, label, num);
    let from = fp::origin(spec, key, num);
    let idle = fp::idle(spec, key);
    with_brush(ui.painter(), |b| {
        say(
            b,
            s,
            label,
            left,
            base,
            Align2::LEFT_CENTER,
            room,
            WORDS,
            W::Regular,
            if idle { p.ink3 } else { p.ink1 },
        );
        fp::slider(
            b,
            s,
            (x0, x1, cy),
            pos,
            Some(from),
            (resp.hovered() || resp.dragged(), idle),
        );
        fp::value_well(b, s, well, (&n, &u), WORDS, idle);
    });
}

/// A real switch from `x` with its words on two lines at its right (`words`: the lines and
/// the wider one's width); the switch and its words take the click. Returns where it ends.
#[allow(clippy::too_many_arguments)]
fn toggle(
    app: &mut CantusApp,
    ui: &egui::Ui,
    track: TrackId,
    spec: &NativeSpec,
    s: &Style,
    (x, top): (f32, f32),
    key: &str,
    words: &(String, Option<String>, f32),
    tip: &'static str,
) -> f32 {
    let p = Pal::of(s);
    let tx = x + s.s(38.0);
    let end = tx + words.2;
    let hit = Rect::from_min_max(pos2(x, top + s.s(22.0)), pos2(end, top + s.s(58.0)));
    let (resp, on) =
        cards::switch_input(app, ui, track, spec, hit, key, true, tip, (0.0, 1.0), false);
    let mut st = State::of(&resp, on);
    // Out of use in the kit's state (a modelled kit and *Never the same hit twice*): the
    // switch in the kit's disabled state, its words in the dim ink (r51 faces8).
    st.disabled = fp::idle(spec, key);
    let ink = if st.disabled { p.ink3 } else { p.ink1 };
    with_brush(ui.painter(), |b| {
        let sw = Rect::from_min_size(pos2(x, top + s.s(31.0)), fp::SWITCH * s.k);
        fp::switch(b, s, sw, on, st);
        let room = words.2 + s.s(4.0);
        let (first, second) = match &words.1 {
            Some(second) => ((words.0.as_str(), 36.0), Some((second.as_str(), 50.0))),
            None => ((words.0.as_str(), 43.0), None),
        };
        for (line, y) in std::iter::once(first).chain(second) {
            say(
                b,
                s,
                line,
                tx,
                top + s.s(y),
                Align2::LEFT_CENTER,
                room,
                WORDS,
                W::Regular,
                ink,
            );
        }
    });
    end
}

/// The pedal's first row (the openness, the hat's opening drawn on a slider, its share in a
/// well) and under it the four openings to hear, from `lx` to `kx1`.
#[allow(clippy::too_many_arguments)]
fn pedal_row(
    app: &mut CantusApp,
    ui: &egui::Ui,
    track: TrackId,
    def: &KitDef,
    s: &Style,
    (lx, x0, x1, kx1): (f32, f32, f32, f32),
    top: f32,
    name: &str,
    lk: &mut Look,
) {
    let p = Pal::of(s);
    let open = cards::openness(def, lk.last_key);
    let pct = format!("{:.0}", open * 100.0);
    let base = top + s.s(ROW1);
    with_brush(ui.painter(), |b| {
        say(
            b,
            s,
            name,
            lx,
            base,
            Align2::LEFT_CENTER,
            x0 - lx,
            WORDS,
            W::Regular,
            p.ink1,
        );
        let (t0, t1) = fp::travel(s, x0, x1);
        fp::slider(
            b,
            s,
            (t0, t1, base - s.s(4.0)),
            open,
            Some(0.0),
            (false, false),
        );
        let well = Rect::from_min_size(
            pos2(x1 + s.s(8.0), base - s.s(13.0)),
            vec2(s.s(WELL_W), s.s(WELL_H)),
        );
        fp::value_well(b, s, well, (&pct, "%"), WORDS, false);
    });
    // r51 faces8 reading pass: 6 between neighbours (was 4).
    let gap = s.s(6.0);
    let n = cards::STOPS.len() as f32;
    let kw = (kx1 - lx - gap * (n - 1.0)) / n;
    // Each opening's word whole: a size down (never under 11) when one would not fit.
    let size = if cards::STOPS
        .iter()
        .all(|(_, l)| iu::width(ui, s, &t(l), WORDS, W::Medium) <= kw - s.s(8.0))
    {
        WORDS
    } else {
        11.0
    };
    for i in 0..cards::STOPS.len() {
        let cell = Rect::from_min_size(
            pos2(lx + (kw + gap) * i as f32, top + s.s(40.0)),
            vec2(kw, s.s(22.0)),
        );
        let (resp, word, now) = cards::stop_input(app, ui, track, def, cell, i, open, lk);
        with_brush(ui.painter(), |b| {
            let face = if resp.hovered() || now {
                crate::kit::color::mix(p.raised, p.ink1, 0.08)
            } else {
                p.raised
            };
            let c = b.snap_rect(cell);
            let rad = s.s(4.0);
            b.rrect(c, rad, Fill::Solid(p.edge));
            b.rrect(c.shrink(b.px()), rad - b.px(), Fill::Solid(face));
            if now {
                b.rrect_stroke(c, rad, s.s(1.2), p.accent);
            }
            iu::words(
                b,
                s,
                &word,
                cell,
                Align2::CENTER_CENTER,
                size,
                W::Medium,
                p.ink1,
            );
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// r51 faces8 fix — the Kit group breathes like the groups beside it: at least 8 pt from
    /// the console's gold line to the names' caps and from the wells' foot to the console's.
    #[test]
    fn the_kit_stack_breathes() {
        let (name, c, well) = kit_stack();
        assert!(name - KIT_CAPS >= 8.0 - 1e-3, "caps {}", name - KIT_CAPS);
        assert!(
            face::CONSOLE - (well + KIT_WELL_H) >= 8.0 - 1e-3,
            "foot {}",
            face::CONSOLE - (well + KIT_WELL_H)
        );
        assert!(
            c - fp::KIT_KNOB * 0.5 - name >= 7.0 - 1e-3,
            "the notch clear of the name"
        );
        assert!(
            well < c + fp::KIT_KNOB * 0.5,
            "the knob's foot over its well"
        );
    }
}
