//! The tempo block (ADR 0052; round 39, `dir-a`'s phase B): the tempo in a well — its whole
//! BPM 15 Regular in ink 1, its thousandths 11 in ink 3, "BPM" 9 SemiBold — drag it, wheel
//! it, double-click for 120; a click on "BPM" taps the tempo (it reads "TAP" in the accent
//! while a run of taps goes on; the average of the last taps, a pause starts again, one undo
//! step per run, `tap`); and the **time signature** in a well that opens its editor: the
//! beats, the note value, the usual metres in one click (`Command::SetTimeSignature`).
//! Compact, the metre leaves the bar for the More panel.
//!
//! With a tempo track (round 29, ADR 0060) the well shows the tempo at the playhead —
//! inside a ramp, its value there — and dragging, the wheel, a double-click and tap tempo
//! set the point the playhead is under (`tempo::edit::set_tempo_at`); the metre well shows
//! the metre in force and its editor edits that change, the bars after it keeping their
//! numbers.

use super::paint::{self as p, ink1, ink2, ink3};
use super::{tip, Style};
use crate::app::CantusApp;
use crate::i18n::t;
use crate::keymap::Action;
use crate::kit::hint::{self, Caps};
use crate::kit::text::{Role, Src};
use crate::kit::{self, with_brush, State};
use cantus_core::TimeSignature;
use egui::{vec2, Align2, Id, Pos2, Rect, Sense, Ui};
use std::cell::RefCell;
use std::fmt::Write as _;

thread_local! {
    static WORDS: RefCell<(String, String)> =
        RefCell::new((String::with_capacity(12), String::with_capacity(8)));
}

/// The tempo well's width: the sheet's 78, wider where "888.888 BPM" needs it.
fn bpm_w(ctx: &egui::Context, s: &Style) -> f32 {
    // The widest of the three faces' figures (round 44): the theme's, the thin face a size
    // taller, the segments.
    let whole = p::measure(ctx, "888", Role::Body, 15.0, s)
        .max(p::measure(ctx, "888", Role::Display, 18.0, s))
        .max(kit::lcd::width("888", 14.0 * s.k));
    let frac =
        p::measure(ctx, ".888", Role::Label, 11.0, s).max(kit::lcd::width(".888", 9.0 * s.k));
    let w = 8.0 * s.k + whole + frac + 3.0 * s.k + unit_w(ctx, s) + 6.0 * s.k;
    w.max(78.0 * s.k)
}

/// The unit's width: "BPM", or "TAP" while tapping.
fn unit_w(ctx: &egui::Context, s: &Style) -> f32 {
    p::measure_key(ctx, "transport.bpm", Role::Micro, 9.0, s).max(p::measure_key(
        ctx,
        "topbar.tap",
        Role::Micro,
        9.0,
        s,
    ))
}

/// The metre well's width: the sheet's 34, wider for "12/8" and "32/32".
fn metre_w(ctx: &egui::Context, s: &Style) -> f32 {
    (p::measure(ctx, "12/16", Role::Body, 12.0, s) + 8.0 * s.k).max(34.0 * s.k)
}

/// The block's widths: compact (the tempo alone) and full (the metre after it, 4 apart).
pub fn widths(ctx: &egui::Context, s: &Style) -> (f32, f32) {
    let b = bpm_w(ctx, s);
    (b, b + 4.0 * s.k + metre_w(ctx, s))
}

pub fn show(app: &mut CantusApp, ui: &mut Ui, r: Rect, s: &Style, compact: bool) {
    let ctx = ui.ctx().clone();
    let row = p::row(r, s);
    let bpm_r = p::cell(row, 0.0, bpm_w(&ctx, s));
    tempo(app, ui, bpm_r, s);
    // MIDI learn mode (round 29, ADR 0062): tap tempo and the tempo itself.
    crate::controllers::learn_spot(
        app,
        ui,
        bpm_r,
        cantus_core::controller::MappingTarget::Tempo,
    );
    if !compact {
        let metre_r = p::cell(row, bpm_r.width() + 4.0 * s.k, metre_w(&ctx, s));
        metre_field(app, ui, metre_r, s);
    }
}

/// The tempo, in a well: drag up or down (Shift for fine), the wheel steps it by one,
/// double-click returns to 120; a click on its unit taps.
fn tempo(app: &mut CantusApp, ui: &mut Ui, well: Rect, s: &Style) {
    let k = s.k;
    let resp = ui.interact(well, Id::new("toolbar-tempo"), Sense::click_and_drag());
    let ur = Rect::from_min_max(
        Pos2::new(well.right() - unit_w(ui.ctx(), s) - 7.0 * k, well.top()),
        well.max,
    );
    let tap_r = ui.interact(ur, Id::new("toolbar-tap"), Sense::click());
    app.topbar.tempo_well = Some(well);
    // A gesture moves the point that governs the playhead by its own amount (review 2:
    // inside a ramp the value shown is the ramp's there, and writing it back moved the
    // ramp's start to it); the value shown is never written back.
    let mut by = 0.0;
    let mut gesture = false;
    if resp.dragged() {
        gesture = true;
        let fine = if ui.input(|i| i.modifiers.shift) {
            0.02
        } else {
            0.25
        };
        by -= (resp.drag_delta().y * fine) as f64;
    }
    if resp.hovered() || tap_r.hovered() {
        // The wheel's own notches (one is one BPM), not the smoothed scroll that spreads
        // a notch over frames (review 2: a notch moved it by five).
        // Fractions (a touchpad, a smooth wheel) add up to a whole step (review 3); a
        // wheel with Ctrl, Cmd or Shift is a zoom or a scroll, never the tempo.
        let notches: f32 = ui.input(|i| {
            i.raw
                .events
                .iter()
                .filter_map(|e| match e {
                    egui::Event::MouseWheel {
                        unit,
                        delta,
                        modifiers,
                        ..
                    } if !(modifiers.ctrl || modifiers.command || modifiers.shift) => {
                        Some(match unit {
                            egui::MouseWheelUnit::Point => delta.y / 40.0,
                            egui::MouseWheelUnit::Line => delta.y,
                            egui::MouseWheelUnit::Page => delta.y * 8.0,
                        })
                    }
                    _ => None,
                })
                .sum()
        });
        if notches != 0.0 {
            let acc = app.topbar.tempo_notches + notches;
            let whole = acc.trunc();
            app.topbar.tempo_notches = acc - whole;
            if whole != 0.0 {
                by += f64::from(whole);
                gesture = true;
            }
        }
    }
    // While Link is followed a gesture moves the session's tempo (round 33). r33:sync
    let by = super::sync::take_tempo_gesture(app, if gesture { by } else { 0.0 }); // r33:sync
    if resp.double_clicked() {
        app.topbar.tempo_rest = 0.0;
        let by = 120.0 - app.tempo_point_now();
        if by != 0.0 {
            app.nudge_tempo_now(by, "tempo");
        }
    } else if gesture && by != 0.0 {
        let rest = app.topbar.tempo_rest;
        app.topbar.tempo_rest = app.nudge_tempo_now(rest + by, "tempo");
    }
    if resp.drag_stopped() {
        app.topbar.tempo_rest = 0.0;
        app.end_gesture();
    }
    if tap_r.clicked() {
        app.run_action(Action::TapTempo);
    }
    crate::controllers::learn_action_spot(app, ui, ur, Action::TapTempo);
    let bpm = super::sync::followed_tempo(app).unwrap_or_else(|| app.tempo_now()); // r33:sync
    let tapping = app.topbar.tap.taps() > 0;
    let st = State::of(&resp, false);
    if tap_r.hovered() {
        let tip = tip(app, "topbar.tap_tip", Some(Action::TapTempo));
        hint::set_text(ui.ctx(), &tip, "", Caps::NONE);
    } else if st.hovered {
        hint::set(
            ui.ctx(),
            &t("workspace.tempo"),
            Caps::PARAM,
            resp.dragged(),
            |b| write!(b, "{bpm:.3} {}", t("transport.bpm")),
        );
    }
    WORDS.with(|v| {
        let mut v = v.borrow_mut();
        let value = &mut v.0;
        value.clear();
        let _ = write!(value, "{bpm:.3}");
        let (whole, frac) = value.split_at(value.find('.').unwrap_or(value.len()));
        with_brush(ui.painter(), |b| {
            b.register(well, "tempo", kit::well::TOKENS, &[]);
            // Round 44: a glass, as the position's (FL's LCD; the owner's three faces).
            let glass = kit::lcd::glass(b, well, s);
            let face = crate::views::owner_look::clock_face();
            p::tint(
                b,
                well,
                s,
                State {
                    hovered: st.hovered || tap_r.hovered(),
                    ..State::REST
                },
                s.t.highlight,
                0.2,
            );
            // r39:lapis2 — the tempo is a readout (the logo's gold in Slate Lapis); round
            // 44, in the face chosen on Appearance, held on its glass.
            use crate::views::owner_look::ClockFace;
            let fit = |c, need| kit::color::ensure_contrast(c, glass, need);
            let ink = match (resp.dragged(), face) {
                (true, _) => fit(s.t.focus, 4.5),
                (false, ClockFace::Gold) => fit(s.t.readout_or(ink1(s), false), 4.5),
                (false, ClockFace::Fine) => fit(s.t.text, 7.0),
                (false, ClockFace::Segments) => {
                    fit(kit::color::mix(s.t.highlight, s.t.text, 0.45), 4.5)
                }
            };
            let fi = if resp.dragged() {
                ink
            } else if face == ClockFace::Segments {
                kit::color::mix(ink, glass, 0.30)
            } else {
                fit(ink3(s), 4.5)
            };
            let x0 = well.left() + 8.0 * k;
            if face == ClockFace::Segments {
                // The whole 14 tall, the thousandths 9, on one baseline; ghosts unlit.
                let ghost = kit::color::mix(glass, s.t.text, if s.t.dark { 0.07 } else { 0.09 });
                let base = well.center().y + 7.0 * k;
                let after = kit::lcd::paint(b, x0, base, 14.0 * k, whole, ink, ghost, s);
                kit::lcd::paint(b, after + 1.5 * k, base, 9.0 * k, frac, fi, ghost, s);
            } else {
                // Gold, the theme's figures; Fine, the clock's thin face, a size taller.
                let (role, px) = if face == ClockFace::Fine {
                    (Role::Display, 18.0)
                } else {
                    (Role::Body, 15.0)
                };
                let ww = p::measure(b.ctx(), whole, role, px, s);
                // One baseline for the whole and its thousandths: both sit on the well's
                // lower third, the larger figure a point higher in its box.
                let wr = Rect::from_min_max(
                    Pos2::new(x0, well.top()),
                    Pos2::new(x0 + ww + 1.0, well.bottom() - 2.0 * k),
                );
                p::words(b, wr, whole, role, px, ink, Align2::LEFT_CENTER, s);
                let fr = Rect::from_min_max(
                    Pos2::new(wr.right() - 1.0, well.top() + 4.0 * k),
                    Pos2::new(ur.left(), well.bottom() - 2.0 * k),
                );
                p::words(b, fr, frac, Role::Label, 11.0, fi, Align2::LEFT_CENTER, s);
            }
            let (unit, ui_ink) = if tapping {
                ("topbar.tap", s.t.highlight)
            } else if tap_r.hovered() {
                ("transport.bpm", ink1(s))
            } else {
                ("transport.bpm", ink3(s))
            };
            let uw = Rect::from_min_max(ur.min, Pos2::new(well.right() - 6.0 * k, ur.bottom()));
            p::words_key(
                b,
                uw,
                unit,
                Role::Micro,
                9.0,
                ui_ink,
                Align2::RIGHT_CENTER,
                s,
            );
        });
    });
}

/// The seconds the tap clock has run (its origin is the first tap of the session).
fn tap_now(app: &mut CantusApp) -> f64 {
    app.topbar
        .tap_origin
        .get_or_insert_with(std::time::Instant::now)
        .elapsed()
        .as_secs_f64()
}

/// A tap (the TAP key, or its shortcut): the tempo follows from the second tap of a run,
/// each run one undo step.
pub fn tap(app: &mut CantusApp) {
    let now = tap_now(app);
    tap_at(app, now);
}

/// [`tap`] at a given time on the tap clock (tests drive the clock).
pub fn tap_at(app: &mut CantusApp, now: f64) {
    // While audio records the tempo holds: said from the first tap (review 6).
    if app.audio_take_running() {
        app.set_status(t("tempo.status.recording"));
        return;
    }
    if app.topbar.tap.taps() > 0 && app.topbar.tap.ended(now) {
        app.end_gesture();
    }
    let tap = app.topbar.tap.tap(now);
    if let Some(bpm) = tap.bpm {
        // Said only when it took (review 5: a refusal while audio records was
        // overwritten by "tapped").
        if app.set_tempo_now(bpm, "tap-tempo") {
            app.set_status(crate::i18n::tf(
                "topbar.tapped",
                &[("bpm", &format!("{bpm:.1}"))],
            ));
        }
    } else {
        app.set_status(t("topbar.tap_more"));
    }
}

/// Once a frame: a run that has ended closes its undo step.
pub fn tap_tick(app: &mut CantusApp) {
    if app.topbar.tap.taps() == 0 {
        return;
    }
    let now = tap_now(app);
    tap_tick_at(app, now);
}

/// [`tap_tick`] at a given time on the tap clock.
pub fn tap_tick_at(app: &mut CantusApp, now: f64) {
    if app.topbar.tap.taps() > 0 && app.topbar.tap.ended(now) {
        app.topbar.tap.clear();
        app.end_gesture();
    }
}

// ---- the time signature --------------------------------------------------------------

/// The metres one click away.
const COMMON: [(u8, u8); 7] = [(2, 4), (3, 4), (4, 4), (5, 4), (6, 8), (7, 8), (12, 8)];
const NOTES: [u8; 4] = [2, 4, 8, 16];

/// Open the editor (screenshots).
pub fn open_metre(ctx: &egui::Context) {
    egui::Popup::open_id(ctx, metre_popup());
}

fn metre_popup() -> Id {
    Id::new("toolbar-metre-editor")
}

pub(super) fn metre_field(app: &mut CantusApp, ui: &mut Ui, well: Rect, s: &Style) {
    let resp = ui.interact(well, Id::new("toolbar-metre"), Sense::click());
    let open = egui::Popup::is_id_open(ui.ctx(), metre_popup());
    let ts = app.metre_now();
    let st = State::of(&resp, open);
    WORDS.with(|v| {
        let mut v = v.borrow_mut();
        let value = &mut v.1;
        value.clear();
        let _ = write!(value, "{ts}");
        if st.hovered {
            let caps = Caps {
                menu: true,
                ..Caps::NONE
            };
            hint::set_text(ui.ctx(), &t("topbar.metre_tip"), value, caps);
        }
        with_brush(ui.painter(), |b| {
            b.register(well, "metre", kit::well::TOKENS, &[]);
            p::well(b, well, s, None);
            p::tint(b, well, s, st.lit(false), s.t.highlight, 0.2);
            let ink = if st.hovered || open { ink1(s) } else { ink2(s) };
            p::words(
                b,
                well,
                value,
                Role::Body,
                12.0,
                ink,
                Align2::CENTER_CENTER,
                s,
            );
        });
    });
    let toggle = resp.clicked();
    if !open && !toggle {
        return;
    }
    egui::Popup::from_response(&resp)
        .id(metre_popup())
        .open_memory(toggle.then_some(egui::SetOpenCommand::Toggle))
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .frame(crate::views::record_options::frame_for(s))
        .gap(4.0)
        .show(|ui| {
            let at = app.engine.position();
            metre_editor(app, ui, at, false)
        });
}

/// The time signature's editor: the beats with ‹ ›, the note value, the usual metres —
/// of the metre in force at `at` (the playhead's for the top bar, a metre chip's own).
pub fn metre_editor(app: &mut CantusApp, ui: &mut Ui, at: cantus_core::Ticks, named: bool) {
    let s = Style::current();
    ui.spacing_mut().item_spacing = vec2(4.0 * s.k, 3.0 * s.k);
    let map = crate::views::bars::map(app.project());
    let ts = map.signature_at(at);
    let mut next = ts;
    if named {
        // Opened on the ruler, maybe for a bar out of view: it says which (review 5).
        let title = crate::i18n::tf("tempo.metre_at_bar", &[("bar", &map.bbt(at).0.to_string())]);
        crate::views::record_options::band_row_src(ui, Src::Str(&title), &s);
    } else {
        crate::views::record_options::band_row(ui, "topbar.metre", &s);
    }
    ui.horizontal(|ui| {
        crate::views::record_options::label(ui, "topbar.metre_beats", &s);
        let mut beats = String::new();
        let _ = write!(beats, "{}", ts.numerator);
        let (_, c) =
            kit::widgets::menu_field(ui, &beats, true, false, &t("topbar.metre_beats"), 120.0);
        if c.prev {
            next.numerator = ts.numerator.saturating_sub(1).max(1);
        }
        if c.next {
            next.numerator = (ts.numerator + 1).min(32);
        }
    });
    ui.horizontal(|ui| {
        crate::views::record_options::label(ui, "topbar.metre_note", &s);
        let labels: Vec<String> = NOTES.iter().map(|n| n.to_string()).collect();
        let srcs: Vec<Src<'_>> = labels.iter().map(|l| Src::Str(l)).collect();
        let mut i = NOTES.iter().position(|n| *n == ts.denominator).unwrap_or(1);
        if kit::widgets::segmented(ui, &mut i, &srcs, &t("topbar.metre_note"), 160.0).changed() {
            next.denominator = NOTES[i];
        }
    });
    ui.horizontal(|ui| {
        crate::views::record_options::label(ui, "topbar.metre_common", &s);
        let labels: Vec<String> = COMMON.iter().map(|(n, d)| format!("{n}/{d}")).collect();
        let srcs: Vec<Src<'_>> = labels.iter().map(|l| Src::Str(l)).collect();
        let mut i = COMMON
            .iter()
            .position(|(n, d)| *n == ts.numerator && *d == ts.denominator)
            .unwrap_or(usize::MAX);
        let before = i;
        let w = crate::views::record_options::CONTROL_W;
        if kit::widgets::segmented(ui, &mut i, &srcs, &t("topbar.metre_common"), w).changed()
            && i != before
        {
            next = TimeSignature::new(COMMON[i].0, COMMON[i].1);
        }
    });
    if next != ts {
        let cmd = cantus_core::tempo::edit::set_metre_at(app.project(), at, next);
        app.exec(cmd);
    }
}
