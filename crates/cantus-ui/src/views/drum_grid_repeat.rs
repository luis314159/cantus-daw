//! r47:drummer (ADR 0183 §7) — note repeat on the drum grid (the owner's pick, 2026-12-08:
//! real notes): with a rate chosen in the toolbar's *Repeat* card, the Paint tool's stroke
//! along a kit's row writes a stroke at every step of the rate instead of every cell of the
//! grid, each its gate's share of the step long, and its velocities as played or rising or
//! falling across the run (`drumfeel::repeat`, the assistant's same law). One undo step a
//! stroke; every note stays editable. The row's swing and humanise play them as they play
//! every note on it.

use super::drum_grid_feel::{caption, card_frame, note, title};
use crate::app::CantusApp;
use crate::i18n::{t, tf};
use crate::kit::popup_fit::PopupFit as _; // r51:window — issue #6
use crate::kit::text::Src;
use crate::kit::{self, Style};
use crate::views::piano_roll::tech::RollPrefs;
use cantus_core::drumfeel::{self, RepeatVelocity};
use cantus_core::{Ticks, PPQ};

/// The rates the card offers, straight (strokes a beat): 1/4, 1/8, 1/16, 1/32; a triplet
/// takes three in the time of two (1/8T, 1/16T, 1/32T).
pub const STRAIGHT: [u8; 4] = [1, 2, 4, 8];
/// The gates the card offers (% of a step).
pub const GATES: [u8; 4] = [25, 50, 75, 100];
/// The velocity a painted stroke takes as played, and a ramp's two ends.
pub const PLAYED: u8 = 100;
pub const SOFT: u8 = 60;
pub const LOUD: u8 = 112;

/// How the velocities run across a stroke: as played, rising, falling.
pub const VEL_FLAT: u8 = 0;
pub const VEL_UP: u8 = 1;
pub const VEL_DOWN: u8 = 2;

/// Strokes a beat for a straight rate and the triplet switch (a quarter has no triplet
/// among the rates offered).
pub fn per_beat(straight: u8, triplet: bool) -> u8 {
    if triplet && straight >= 2 {
        straight * 3 / 2
    } else {
        straight
    }
}

/// A rate's straight value and whether it is a triplet (`per_beat`'s inverse).
pub fn split(rate: u8) -> (u8, bool) {
    match rate {
        3 | 6 | 12 | 24 => (rate * 2 / 3, true),
        r => (r, false),
    }
}

/// The repeat the settings hold, when it is on: strokes a beat, gate, velocity's way.
pub fn active(prefs: &RollPrefs) -> Option<(u8, u8, u8)> {
    (prefs.drum_repeat > 0).then_some((
        prefs.drum_repeat,
        prefs.drum_repeat_gate.clamp(1, 100),
        prefs.drum_repeat_vel,
    ))
}

/// The step a stroke stands on: `raw` (content ticks) floored to the rate on the
/// timeline's beats (`to_tl` the content's offset on it), and the stroke's length.
pub fn cell(raw: Ticks, to_tl: Ticks, rate: u8, gate: u8) -> (Ticks, Ticks) {
    let step = PPQ / i64::from(rate.clamp(1, 32));
    let tl = raw.0 + to_tl.0;
    let start = Ticks(tl.div_euclid(step) * step - to_tl.0);
    (start, Ticks((step * i64::from(gate) / 100).max(1)))
}

/// The velocities of a run of `n` strokes, the first first (the assistant's law).
pub fn velocities(n: usize, way: u8) -> Vec<u8> {
    let v = match way {
        VEL_UP => RepeatVelocity::Ramp {
            from: SOFT,
            to: LOUD,
        },
        VEL_DOWN => RepeatVelocity::Ramp {
            from: LOUD,
            to: SOFT,
        },
        _ => RepeatVelocity::Flat(PLAYED),
    };
    let end = Ticks(n as i64 * PPQ);
    drumfeel::repeat(Ticks::ZERO, end, 1, 50, v)
        .into_iter()
        .map(|(_, _, v)| v)
        .collect()
}

/// The end of a Paint stroke that repeated: a rising or falling run's velocities laid
/// across it, merged into the stroke's undo step.
pub fn finish(app: &mut CantusApp, track: cantus_core::TrackId, clip: cantus_core::ClipId) {
    let run = std::mem::take(&mut app.piano_roll.paint_run);
    let Some((_, _, way)) = active(&app.settings.roll) else {
        return;
    };
    if way == VEL_FLAT || run.len() < 2 {
        return;
    }
    let Some(c) = app.project().track(track).and_then(|t| t.clip(clip)) else {
        return;
    };
    let mut notes: Vec<cantus_core::Note> = c
        .notes
        .iter()
        .filter(|n| run.contains(&n.id))
        .cloned()
        .collect();
    notes.sort_by_key(|n| (n.start, n.pitch));
    for (n, v) in notes.iter_mut().zip(velocities(run.len(), way)) {
        n.velocity = v;
    }
    let key = cantus_core::MergeKey::of(&("paint", app.piano_roll.paint_stroke()));
    app.exec_merging(cantus_core::Command::SetNotes { track, clip, notes }, key);
}

const CAP_W: f32 = 92.0;
const CARD_W: f32 = 320.0;

/// The toolbar's *Repeat* card: its rate (or off), triplet, gate and velocities.
pub fn card(app: &mut CantusApp, ui: &mut egui::Ui) {
    let mut p = app.settings.roll.clone();
    title(ui, &t("drummer.repeat.title"), CAP_W + CARD_W);
    let (straight, triplet) = split(p.drum_repeat);
    ui.horizontal(|ui| {
        caption(ui, "drummer.repeat.rate", CAP_W);
        let mut sel = STRAIGHT
            .iter()
            .position(|r| *r == straight)
            .map_or(0, |i| i + 1);
        let l = [
            Src::Key("drummer.repeat.rate_off"),
            Src::Str("1/4"),
            Src::Str("1/8"),
            Src::Str("1/16"),
            Src::Str("1/32"),
        ];
        let name = t("drummer.repeat.rate");
        if kit::widgets::segmented(ui, &mut sel, &l, &name, CARD_W - 104.0).changed() {
            p.drum_repeat = if sel == 0 {
                0
            } else {
                per_beat(STRAIGHT[sel - 1], triplet)
            };
        }
        ui.add_space(Style::current().s(4.0));
        let mut on = triplet;
        let can = p.drum_repeat >= 2;
        let name = t("drummer.repeat.triplet");
        let r = kit::widgets::led_button_if(
            ui,
            &mut on,
            Src::Key("drummer.repeat.triplet"),
            &name,
            100.0,
            can,
        );
        if r.changed() && can {
            p.drum_repeat = per_beat(split(p.drum_repeat).0, on);
        }
    });
    ui.horizontal(|ui| {
        caption(ui, "drummer.repeat.gate", CAP_W);
        let words: Vec<String> = GATES.iter().map(|g| format!("{g} %")).collect();
        let l: Vec<Src<'_>> = words.iter().map(|w| Src::Str(w)).collect();
        let mut sel = GATES
            .iter()
            .position(|g| *g == p.drum_repeat_gate)
            .unwrap_or(usize::MAX);
        let name = t("drummer.repeat.gate");
        if kit::widgets::segmented(ui, &mut sel, &l, &name, CARD_W).changed() {
            p.drum_repeat_gate = GATES[sel];
        }
    });
    ui.horizontal(|ui| {
        caption(ui, "drummer.repeat.velocity", CAP_W);
        let l = [
            Src::Key("drummer.repeat.vel_flat"),
            Src::Key("drummer.repeat.vel_up"),
            Src::Key("drummer.repeat.vel_down"),
        ];
        let mut sel = usize::from(p.drum_repeat_vel.min(VEL_DOWN));
        let name = t("drummer.repeat.velocity");
        if kit::widgets::segmented(ui, &mut sel, &l, &name, CARD_W).changed() {
            p.drum_repeat_vel = sel as u8;
        }
    });
    ui.horizontal(|ui| {
        caption(ui, "", CAP_W);
        let (from, to) = match p.drum_repeat_vel {
            VEL_UP => (SOFT, LOUD),
            VEL_DOWN => (LOUD, SOFT),
            _ => (PLAYED, PLAYED),
        };
        let words = if from == to {
            tf("drummer.repeat.at", &[("v", &from)])
        } else {
            tf("drummer.repeat.range", &[("from", &from), ("to", &to)])
        };
        kit::widgets::readout(ui, &words, false, &t("drummer.repeat.velocity"), 150.0);
    });
    note(ui, "drummer.repeat.how", CAP_W + CARD_W);
    if p != app.settings.roll {
        app.settings.roll = p;
        app.store_settings();
    }
}

/// The card under the toolbar's field `r`, opened by its click.
pub fn field_card(app: &mut CantusApp, r: &egui::Response) {
    egui::Popup::menu(r)
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .frame(card_frame())
        .show_fit(|ui| card(app, ui));
}
