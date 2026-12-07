//! r46:clip-make — the *Make…* panel's body (ADR 0180 §5): the kinds and presets, the
//! picture, the source, and the six sections (`clip_make_panel` holds the frame).

use super::clip_make_panel::{
    aim_again, kinds_and_presets, knob, note, picture, relay_bars, section, set, source_line,
    voice_index, Open,
};
use crate::app::CantusApp;
use crate::i18n::{t, tf};
use crate::kit::text::Src;
use crate::kit::with_brush;
use crate::kit::Style;
use cantus_core::make::{Aim, Make, MakeVoice};
use egui::{Sense, Ui, Vec2};

/// The delay notes offered, in beats.
const NOTES: [(f64, &str); 3] = [(0.25, "1/16"), (0.5, "1/8"), (1.0, "1/4")];
/// The silences offered before the cut, in beats.
const SILENCES: [f64; 3] = [0.0, 0.5, 1.0];

fn bars_of(app: &CantusApp, o: &Open) -> u32 {
    let p = app.project();
    let bar = p.time_signature.ticks_per_bar().0.max(1);
    p.track(o.track)
        .and_then(|t| t.clip(o.clip))
        .map_or(1, |c| ((c.length.0 + bar / 2) / bar).max(1) as u32)
}

/// The section the riser ends on, if one starts where it ends.
fn target(app: &CantusApp, o: &Open) -> Option<String> {
    let p = app.project();
    let end = p.track(o.track)?.clip(o.clip)?.end();
    p.sections
        .iter()
        .find(|s| s.start == end)
        .map(|s| s.name.clone())
        .or_else(|| {
            p.markers
                .iter()
                .find(|m| m.tick == end)
                .map(|m| m.name.clone())
        })
}

pub fn body(app: &mut CantusApp, ui: &mut Ui, o: &mut Open, make: &Make) {
    let s = Style::current();
    let k = s.k;
    kinds_and_presets(app, ui, o, make);
    let bars = bars_of(app, o);
    let name = target(app, o);
    let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 230.0 * k), Sense::hover());
    with_brush(ui.painter(), |b| {
        picture(b, r, &s, make, bars, name.as_deref())
    });
    source_line(app, ui, make);
    let r_s = make.kind.riser().clone();
    ui.horizontal_top(|ui| {
        // Length: the bars, where it ends, *Aim again*.
        ui.vertical(|ui| {
            section(ui, "make.band.length", 180.0);
            ui.horizontal(|ui| {
                note(ui, &tf("make.bars", &[("n", &bars.to_string())]), 100.0);
                if crate::views::audio_parts::button(ui, "−", false, bars > 1, 26.0).clicked() {
                    relay_bars(app, o, make, bars - 1);
                }
                if crate::views::audio_parts::button(ui, "+", false, bars < 16, 26.0).clicked() {
                    relay_bars(app, o, make, bars + 1);
                }
            });
            note(ui, &t("make.aim"), 180.0);
            let aims = [Aim::Section, Aim::Marker, Aim::Playhead];
            let mut i = aims.iter().position(|a| *a == o.aim).unwrap_or(0);
            crate::kit::widgets::segmented(
                ui,
                &mut i,
                &[
                    Src::Key("make.aim.section"),
                    Src::Key("make.aim.marker"),
                    Src::Key("make.aim.playhead"),
                ],
                &t("make.aim"),
                180.0,
            );
            o.aim = aims[i];
            if crate::views::audio_parts::button(ui, &t("make.aim_again"), false, true, 180.0)
                .clicked()
            {
                aim_again(app, o, make, bars);
            }
        });
        // Pitch: semitones, the curve, tape or voice.
        ui.vertical(|ui| {
            section(ui, "make.band.pitch", 220.0);
            ui.horizontal(|ui| {
                knob(
                    app,
                    ui,
                    o,
                    make,
                    "make.semitones",
                    r_s.semitones,
                    -24.0..=24.0,
                    12.0,
                    false,
                    "st",
                    |m, v| {
                        m.kind.riser_mut().semitones = v.round();
                    },
                );
                knob(
                    app,
                    ui,
                    o,
                    make,
                    "make.curve",
                    r_s.tension * 100.0,
                    -100.0..=100.0,
                    60.0,
                    false,
                    "%",
                    |m, v| {
                        m.kind.riser_mut().tension = v / 100.0;
                    },
                );
            });
            note(ui, &t("make.formants"), 220.0);
            let mut i = voice_index(r_s.voice);
            let was = i;
            crate::kit::widgets::segmented(
                ui,
                &mut i,
                &[Src::Key("make.voice.tape"), Src::Key("make.voice.voice")],
                &t("make.formants"),
                220.0,
            );
            if i != was {
                let mut m = make.clone();
                m.kind.riser_mut().voice = if i == 0 {
                    MakeVoice::Tape
                } else {
                    MakeVoice::Voice
                };
                set(app, o, "voice", m);
                app.end_gesture();
            }
        });
        // Filter: from, to, resonance.
        ui.vertical(|ui| {
            section(ui, "make.band.filter", 200.0);
            ui.horizontal(|ui| {
                knob(
                    app,
                    ui,
                    o,
                    make,
                    "make.filter_from",
                    r_s.filter_from_hz,
                    20.0..=20_000.0,
                    250.0,
                    true,
                    "Hz",
                    |m, v| {
                        m.kind.riser_mut().filter_from_hz = v;
                    },
                );
                knob(
                    app,
                    ui,
                    o,
                    make,
                    "make.filter_to",
                    r_s.filter_to_hz,
                    20.0..=20_000.0,
                    20_000.0,
                    true,
                    "Hz",
                    |m, v| {
                        m.kind.riser_mut().filter_to_hz = v;
                    },
                );
                knob(
                    app,
                    ui,
                    o,
                    make,
                    "make.resonance",
                    r_s.resonance * 100.0,
                    0.0..=90.0,
                    15.0,
                    false,
                    "%",
                    |m, v| {
                        m.kind.riser_mut().resonance = v / 100.0;
                    },
                );
            });
            note(ui, &t("make.filter_note"), 200.0);
        });
        // Space: reverb, delay, the delay's note.
        ui.vertical(|ui| {
            section(ui, "make.band.space", 180.0);
            ui.horizontal(|ui| {
                knob(
                    app,
                    ui,
                    o,
                    make,
                    "make.reverb",
                    r_s.reverb * 100.0,
                    0.0..=100.0,
                    40.0,
                    false,
                    "%",
                    |m, v| {
                        m.kind.riser_mut().reverb = v / 100.0;
                    },
                );
                knob(
                    app,
                    ui,
                    o,
                    make,
                    "make.delay",
                    r_s.delay * 100.0,
                    0.0..=100.0,
                    25.0,
                    false,
                    "%",
                    |m, v| {
                        m.kind.riser_mut().delay = v / 100.0;
                    },
                );
            });
            let mut i = NOTES
                .iter()
                .position(|(b, _)| (*b - r_s.delay_beats).abs() < 1e-9)
                .unwrap_or(1);
            let was = i;
            let labels: Vec<Src<'_>> = NOTES.iter().map(|(_, w)| Src::Str(w)).collect();
            crate::kit::widgets::segmented(ui, &mut i, &labels, &t("make.delay_note"), 180.0);
            if i != was {
                let mut m = make.clone();
                m.kind.riser_mut().delay_beats = NOTES[i].0;
                set(app, o, "delay-note", m);
                app.end_gesture();
            }
            note(ui, &t("make.space_note"), 180.0);
        });
        // Width.
        ui.vertical(|ui| {
            section(ui, "make.band.width", 90.0);
            knob(
                app,
                ui,
                o,
                make,
                "make.width",
                r_s.width * 100.0,
                0.0..=200.0,
                150.0,
                false,
                "%",
                |m, v| {
                    m.kind.riser_mut().width = v / 100.0;
                },
            );
        });
        // End: the starting level, the silence before the cut.
        ui.vertical(|ui| {
            section(ui, "make.band.end", 150.0);
            knob(
                app,
                ui,
                o,
                make,
                "make.level_from",
                r_s.level_from_db,
                -48.0..=0.0,
                -12.0,
                false,
                "dB",
                |m, v| {
                    m.kind.riser_mut().level_from_db = v;
                },
            );
            note(ui, &t("make.silence"), 150.0);
            let mut i = SILENCES
                .iter()
                .position(|b| (*b - r_s.silence_beats).abs() < 1e-9)
                .unwrap_or(0);
            let was = i;
            crate::kit::widgets::segmented(
                ui,
                &mut i,
                &[Src::Key("make.silence.none"), Src::Str("½"), Src::Str("1")],
                &t("make.silence"),
                150.0,
            );
            if i != was {
                let mut m = make.clone();
                m.kind.riser_mut().silence_beats = SILENCES[i];
                set(app, o, "silence", m);
                app.end_gesture();
            }
        });
    });
}
