//! The lanes' names beside the piano roll's keys: whole, or a whole short word, at the
//! narrowest keyboard, in both languages, every face of the themes and every text size a
//! theme may ask for (round 51) — read from the kit's own note of what it could not paint.

use super::super::{calm, keys};
use super::*;
use crate::i18n::{set_thread_locale, Locale};
use crate::kit::system::{set_face, Face};
use crate::kit::text::probe;
use cantus_core::model::note_expr::ExprKind;

/// Every lane a roll can show.
fn every_row() -> Vec<LaneRow> {
    let mut out = vec![LaneRow::Velocity, LaneRow::Release, LaneRow::Art];
    out.extend(StepProp::ALL.map(LaneRow::Step));
    out.extend(ExprKind::ALL.map(LaneRow::Expr));
    out.extend([LaneKind::PitchBend, LaneKind::Pressure].map(LaneRow::Ctl));
    out.extend((0..=MAX_CC).map(|n| LaneRow::Ctl(LaneKind::Cc(n))));
    out
}

/// A roll's look, and how wide its keys are at their narrowest.
#[derive(Copy, Clone, Debug, PartialEq)]
enum Roll {
    /// The board's look at the farthest zoom.
    Keys,
    /// The board's look on a kit's pads.
    Pads,
    /// The look before the board's.
    Old,
    /// The calm drum grid.
    Calm,
}

#[test]
fn every_lane_s_name_is_whole_at_the_narrowest_keyboard() {
    let rows = every_row();
    let mut cut = Vec::new();
    let mut short = std::collections::BTreeSet::new();
    for face in Face::ALL {
        set_face(face);
        let ctx = egui::Context::default();
        crate::design::install_fonts(&ctx);
        crate::design::install_style(&ctx);
        ctx.run_ui(egui::RawInput::default(), |_| {})
            .textures_delta
            .clear();
        for text_scale in [0.8, 1.0, 1.2, 1.4] {
            let mut s = Style::current();
            s.t.text_scale = text_scale;
            for locale in [Locale::En, Locale::Es] {
                set_thread_locale(locale);
                for roll in [Roll::Keys, Roll::Pads, Roll::Old, Roll::Calm] {
                    // The drum grid's columns follow their names; its steps' are held at the
                    // themes' own size.
                    if roll == Roll::Calm && text_scale > 1.0 {
                        continue;
                    }
                    let w = match roll {
                        Roll::Keys | Roll::Old => {
                            keys::width_for(0.0).max(keys::NARROWEST * text_scale)
                        }
                        Roll::Pads => super::super::PAD_KEYS_W,
                        Roll::Calm => calm::KEYS_W,
                    };
                    let kit = matches!(roll, Roll::Pads | Roll::Calm);
                    let v = LanesView {
                        kit,
                        calm: roll == Roll::Calm,
                        lined: matches!(roll, Roll::Keys | Roll::Pads),
                        ..LanesView::default()
                    };
                    let h = 60.0;
                    let at: Vec<RowRects> = rows
                        .iter()
                        .enumerate()
                        .map(|(i, row)| {
                            let y = i as f32 * h;
                            RowRects {
                                row: *row,
                                cell: Rect::from_min_size(pos2(0.0, y), vec2(w, h)),
                                body: Rect::from_min_size(pos2(w, y), vec2(400.0, h)),
                            }
                        })
                        .collect();
                    probe::start();
                    ctx.run_ui(egui::RawInput::default(), |ui| {
                        crate::kit::with_brush(ui.painter(), |b| {
                            if v.calm {
                                calm::notes::cells(b, &v, &at, None, &s);
                            } else {
                                paint_cells(b, &v, &at, &s);
                            }
                            for rr in &at {
                                if v.lined && rr.row == LaneRow::Velocity {
                                    super::super::paint::velocity_scale(b, rr.cell, rr.body, &s);
                                } else {
                                    paint_name(b, rr.row, rr.body, v.kit, v.calm, &s);
                                }
                            }
                        });
                    })
                    .textures_delta
                    .clear();
                    let who = format!("{face:?} x{text_scale} {locale:?} {roll:?}");
                    let hint = t("drum_look.all_hint"); // a hint, not a name
                    for c in probe::take().into_iter().filter(|c| c.full != hint) {
                        cut.push(format!("{who}: {:?} as {:?}", c.full, c.shown));
                    }
                    for c in probe::take_shorts() {
                        assert_eq!(c.shown, t("pianoroll.velocity.short"), "{who}");
                        short.insert(format!("{locale:?} {roll:?}: {} for {}", c.shown, c.full));
                    }
                }
            }
        }
    }
    set_thread_locale(Locale::En);
    set_face(Face::ALL[0]);
    for s in &short {
        eprintln!("{s}");
    }
    assert!(cut.is_empty(), "{} cut:\n{}", cut.len(), cut.join("\n"));
    // The narrowest keyboard asked for the short word: this measures something.
    for l in ["En Keys", "Es Keys"] {
        assert!(short.iter().any(|s| s.starts_with(l)), "{l}: {short:?}");
    }
}
