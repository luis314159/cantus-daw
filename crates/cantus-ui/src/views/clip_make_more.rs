//! r46:clip-make — the *Make…* panel's groups for the reverse swell, the reverse, the tape
//! stop and the stutter build (ADR 0180 §6), in the riser's look (`clip_make_rows`).

use super::clip_make_panel::{decimal, list, set, Open};
use super::clip_make_rows::{
    at, deck, fmt_beats, fmt_count, fmt_curve, fmt_db, fmt_pct, fmt_semis, knob, length_deck, seg,
    words,
};
use crate::app::CantusApp;
use crate::i18n::{t, tf};
use crate::kit::text::Src;
use crate::kit::Style;
use cantus_core::make::{Make, MakeKind};
use egui::{Pos2, Rect, Ui};

/// The stutter's first steps, beats.
const STEPS: [(f64, &str); 4] = [(2.0, "1/2"), (1.0, "1/4"), (0.5, "1/8"), (0.25, "1/16")];

/// The groups of the kind open, from `top` (points) under the picture.
#[allow(clippy::too_many_arguments)]
pub(super) fn decks(
    app: &mut CantusApp,
    ui: &mut Ui,
    o: &mut Open,
    make: &Make,
    org: Pos2,
    top: f32,
    width: f32,
) {
    let k = Style::current().k;
    let row = |x: f32, w: f32| at(org, x, top, w, 220.0);
    let rate = {
        let p = app.project();
        p.track(o.track)
            .and_then(|t| t.clip(o.clip))
            .and_then(|c| c.audio.as_ref())
            .and_then(|a| p.audio_source(a.source))
            .map_or(48_000, |s| s.sample_rate)
    };
    let window = tf(
        "make.window_len",
        &[("secs", &decimal(make.window_s(rate), 1))],
    );
    match make.kind.clone() {
        MakeKind::Swell(sw) => {
            let r0 = row(0.0, 236.0);
            deck(ui, r0, "make.band.length");
            knob(
                app,
                ui,
                o,
                make,
                Pos2::new(r0.left() + 60.0 * k, r0.top() + 96.0 * k),
                true,
                "make.swell_beats",
                sw.beats as f32,
                0.25..=16.0,
                2.0,
                false,
                fmt_beats,
                |m, v| {
                    if let MakeKind::Swell(s) = &mut m.kind {
                        s.beats = f64::from((v * 4.0).round() / 4.0);
                    }
                },
            );
            let line = Rect::from_min_size(
                Pos2::new(r0.left() + 12.0 * k, r0.top() + 182.0 * k),
                egui::Vec2::new(r0.width() - 24.0 * k, 26.0 * k),
            );
            let lbl = [
                Src::Key("make.swell.with_note"),
                Src::Key("make.swell.alone"),
            ];
            if let Some(j) = seg(
                ui,
                line,
                usize::from(!sw.with_note),
                &lbl,
                &t("make.swell.with_note"),
            ) {
                let mut m = make.clone();
                if let MakeKind::Swell(s) = &mut m.kind {
                    s.with_note = j == 0;
                }
                super::clip_make_panel::relay(app, o, make, m.kind, 1, None);
                return;
            }
            let r1 = row(244.0, 220.0);
            deck(ui, r1, "make.band.reverb");
            knob(
                app,
                ui,
                o,
                make,
                Pos2::new(r1.left() + 56.0 * k, r1.top() + 92.0 * k),
                false,
                "make.size",
                sw.size * 100.0,
                0.0..=100.0,
                85.0,
                false,
                fmt_pct,
                |m, v| {
                    if let MakeKind::Swell(s) = &mut m.kind {
                        s.size = v / 100.0;
                    }
                },
            );
            knob(
                app,
                ui,
                o,
                make,
                Pos2::new(r1.left() + 156.0 * k, r1.top() + 92.0 * k),
                false,
                "make.damping",
                sw.damping * 100.0,
                0.0..=100.0,
                35.0,
                false,
                fmt_pct,
                |m, v| {
                    if let MakeKind::Swell(s) = &mut m.kind {
                        s.damping = v / 100.0;
                    }
                },
            );
            let r2 = row(472.0, 140.0);
            deck(ui, r2, "make.band.level");
            knob(
                app,
                ui,
                o,
                make,
                Pos2::new(r2.center().x, r2.top() + 92.0 * k),
                false,
                "make.swell_level",
                sw.level_db,
                -24.0..=12.0,
                0.0,
                false,
                fmt_db,
                |m, v| {
                    if let MakeKind::Swell(s) = &mut m.kind {
                        s.level_db = v.round();
                    }
                },
            );
            note_deck(
                ui,
                row(620.0, width - 620.0),
                &t("make.swell.note"),
                &window,
            );
        }
        MakeKind::Reverse => {
            note_deck(ui, row(0.0, width), &t("make.reverse.note"), &window);
        }
        MakeKind::TapeStop(ts) => {
            note_deck(ui, row(0.0, 236.0), &t("make.stop.note"), &window);
            let r1 = row(244.0, 330.0);
            deck(ui, r1, "make.band.stop");
            let y = r1.top() + 96.0 * k;
            knob(
                app,
                ui,
                o,
                make,
                Pos2::new(r1.left() + 60.0 * k, y),
                true,
                "make.stop_beats",
                ts.beats as f32,
                0.25..=16.0,
                1.0,
                false,
                fmt_beats,
                |m, v| {
                    if let MakeKind::TapeStop(s) = &mut m.kind {
                        s.beats = f64::from((v * 4.0).round() / 4.0);
                    }
                },
            );
            knob(
                app,
                ui,
                o,
                make,
                Pos2::new(r1.left() + 170.0 * k, y),
                false,
                "make.stop_depth",
                ts.depth,
                -60.0..=-1.0,
                -36.0,
                false,
                fmt_semis,
                |m, v| {
                    if let MakeKind::TapeStop(s) = &mut m.kind {
                        s.depth = v.round();
                    }
                },
            );
            knob(
                app,
                ui,
                o,
                make,
                Pos2::new(r1.left() + 264.0 * k, y),
                false,
                "make.curve",
                ts.tension * 100.0,
                -100.0..=100.0,
                0.0,
                false,
                fmt_curve,
                |m, v| {
                    if let MakeKind::TapeStop(s) = &mut m.kind {
                        s.tension = v / 100.0;
                    }
                },
            );
        }
        MakeKind::Stutter(st) => {
            length_deck(app, ui, o, make, row(0.0, 186.0));
            let r1 = row(194.0, 260.0);
            deck(ui, r1, "make.band.rhythm");
            words(
                ui,
                Rect::from_min_size(
                    Pos2::new(r1.left() + 12.0 * k, r1.top() + 40.0 * k),
                    egui::Vec2::new(110.0 * k, 26.0 * k),
                ),
                &t("make.first_step"),
                true,
            );
            let names: Vec<String> = STEPS.iter().map(|(_, w)| w.to_string()).collect();
            let i = STEPS
                .iter()
                .position(|(b, _)| (*b - st.start_beats).abs() < 1e-9)
                .unwrap_or(1);
            let lr = Rect::from_min_size(
                Pos2::new(r1.left() + 124.0 * k, r1.top() + 40.0 * k),
                egui::Vec2::new(r1.width() - 136.0 * k, 26.0 * k),
            );
            if let Some(j) = list(ui, o, "first-step", lr, &names[i], &names) {
                let mut m = make.clone();
                if let MakeKind::Stutter(s) = &mut m.kind {
                    s.start_beats = STEPS[j].0;
                }
                set(app, o, "first-step", m);
                app.end_gesture();
            }
            knob(
                app,
                ui,
                o,
                make,
                Pos2::new(r1.center().x, r1.top() + 130.0 * k),
                false,
                "make.steps",
                f32::from(st.steps),
                1.0..=6.0,
                4.0,
                false,
                fmt_count,
                |m, v| {
                    if let MakeKind::Stutter(s) = &mut m.kind {
                        s.steps = v.round().clamp(1.0, 6.0) as u8;
                    }
                },
            );
            let r2 = row(462.0, 140.0);
            deck(ui, r2, "make.band.gate");
            knob(
                app,
                ui,
                o,
                make,
                Pos2::new(r2.center().x, r2.top() + 92.0 * k),
                false,
                "make.gate",
                st.gate * 100.0,
                5.0..=100.0,
                85.0,
                false,
                fmt_pct,
                |m, v| {
                    if let MakeKind::Stutter(s) = &mut m.kind {
                        s.gate = v / 100.0;
                    }
                },
            );
            let r3 = row(610.0, 150.0);
            deck(ui, r3, "make.band.end");
            knob(
                app,
                ui,
                o,
                make,
                Pos2::new(r3.center().x, r3.top() + 92.0 * k),
                false,
                "make.level_from",
                st.level_from_db,
                -48.0..=0.0,
                0.0,
                false,
                fmt_db,
                |m, v| {
                    if let MakeKind::Stutter(s) = &mut m.kind {
                        s.level_from_db = v.round();
                    }
                },
            );
            note_deck(ui, row(768.0, width - 768.0), &t("make.stutter.note"), "");
        }
        _ => {}
    }
}

/// A group of words: what the kind does and how long it lasts.
fn note_deck(ui: &mut Ui, rect: Rect, what: &str, how_long: &str) {
    let k = Style::current().k;
    deck(ui, rect, "make.band.about");
    let x = rect.left() + 12.0 * k;
    let w = rect.width() - 24.0 * k;
    let mut y = rect.top() + 40.0 * k;
    for line in what
        .split('\n')
        .chain(std::iter::once(how_long))
        .filter(|l| !l.is_empty())
    {
        words(
            ui,
            Rect::from_min_size(Pos2::new(x, y), egui::Vec2::new(w, 20.0 * k)),
            line,
            false,
        );
        y += 22.0 * k;
    }
}
