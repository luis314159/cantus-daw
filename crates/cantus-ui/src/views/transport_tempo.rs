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
use crate::kit::popup_fit::PopupFit as _; // r51:window — issue #6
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

/// A part of the tempo's number (round 51, the owner's request, FL's way): the whole BPM,
/// or one of its three decimals — each its own control. Under the hand it is underlined in
/// the accent; a drag or the wheel steps it by its own amount.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Part {
    Whole,
    Tenths,
    Hundredths,
    Thousandths,
}

impl Part {
    pub const ALL: [Part; 4] = [
        Part::Whole,
        Part::Tenths,
        Part::Hundredths,
        Part::Thousandths,
    ];

    /// One step of this part, in BPM.
    pub fn step(self) -> f64 {
        match self {
            Part::Whole => 1.0,
            Part::Tenths => 0.1,
            Part::Hundredths => 0.01,
            Part::Thousandths => 0.001,
        }
    }

    /// The decimals its change is written with in the pill.
    fn decimals(self) -> usize {
        self as usize
    }

    /// What the help line calls it.
    fn key(self) -> &'static str {
        match self {
            Part::Whole => "tempo_digits.whole",
            Part::Tenths => "tempo_digits.tenths",
            Part::Hundredths => "tempo_digits.hundredths",
            Part::Thousandths => "tempo_digits.thousandths",
        }
    }
}

/// Points of travel a drag takes for one step: four, so the whole BPM moves as it always
/// did (a quarter of a BPM a point) and each decimal moves the same way at its own scale.
const DRAG_PT: f32 = 4.0;
/// Shift makes a drag this many times finer, on any part.
const FINE: f64 = 10.0;

/// The tempo's number as drawn in `well`: each part's glyphs (left and right) and where it
/// takes the pointer (the well's height, the gaps between the parts shared out, the last up
/// to the unit).
struct Spans {
    glyphs: [(f32, f32); 4],
    hits: [Rect; 4],
}

/// Where the whole and its three decimals fall, for the face the clock is drawn in: the
/// same measures the drawing uses (the whole at `x0`, the decimals right after it).
fn spans(
    ctx: &egui::Context,
    well: Rect,
    unit_left: f32,
    s: &Style,
    face: crate::views::owner_look::ClockFace,
    whole: &str,
    frac: &str,
) -> Spans {
    use crate::views::owner_look::ClockFace;
    let k = s.k;
    let x0 = well.left() + 8.0 * k;
    // The whole's width, where the decimals start, and the width of the first `n`
    // characters of `frac` in the face's decimals (`pre[n]`).
    let mut pre = [0.0f32; 5];
    let (ww, fx) = if face == ClockFace::Segments {
        for (n, w) in pre.iter_mut().enumerate().skip(1) {
            *w = kit::lcd::width(frac.get(..n).unwrap_or(frac), 9.0 * k);
        }
        let ww = kit::lcd::width(whole, 14.0 * k);
        (ww, x0 + ww + 1.5 * k)
    } else {
        let (role, px) = if face == ClockFace::Fine {
            (Role::Display, 18.0)
        } else {
            (Role::Body, 15.0)
        };
        for (n, w) in pre.iter_mut().enumerate().skip(1) {
            *w = p::measure(ctx, frac.get(..n).unwrap_or(frac), Role::Label, 11.0, s);
        }
        let ww = p::measure(ctx, whole, role, px, s);
        (ww, x0 + ww)
    };
    let mut glyphs = [(x0, x0 + ww); 4];
    for (i, g) in glyphs.iter_mut().enumerate().skip(1) {
        *g = (fx + pre[i], fx + pre[i + 1]);
    }
    let mut cuts = [well.left(), 0.0, 0.0, 0.0, unit_left.max(glyphs[3].1)];
    for i in 1..4 {
        cuts[i] = 0.5 * (glyphs[i - 1].1 + glyphs[i].0);
    }
    let hits = std::array::from_fn(|i| {
        Rect::from_min_max(
            Pos2::new(cuts[i], well.top()),
            Pos2::new(cuts[i + 1], well.bottom()),
        )
    });
    Spans { glyphs, hits }
}

/// The part of the number at `x`, if the pointer is over the well.
fn part_at(hits: &[Rect; 4], pos: Pos2) -> Option<Part> {
    hits.iter()
        .position(|r| r.contains(pos))
        .map(|i| Part::ALL[i])
}

/// The wheel's notches this frame over a control (one is one step), not the smoothed
/// scroll that spreads a notch over frames (review 2: a notch moved it by five). Fractions
/// (a touchpad, a smooth wheel) are the caller's to add up (review 3); a wheel with Ctrl,
/// Cmd or Shift is a zoom or a scroll, never the control.
fn notches(ui: &Ui) -> f32 {
    ui.input(|i| {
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
    })
}

/// A typed tempo ("128", "128.5", "128,5 BPM"), held to thousandths between 20 and 999.
pub fn parse_typed(words: &str) -> Option<f64> {
    let w = words.trim().to_lowercase();
    let w = w.trim_end_matches("bpm").trim().replace(',', ".");
    let v: f64 = w.parse().ok().filter(|v: &f64| v.is_finite())?;
    Some(((v * 1000.0).round() / 1000.0).clamp(20.0, 999.0))
}

/// The tempo, in a well, FL's way (round 51): each part of the number — the whole BPM, its
/// tenths, hundredths and thousandths — is its own control; the part under the hand is
/// underlined in the accent, a drag (Shift ten times finer) or the wheel steps it, a pill
/// says the change while dragging. A double-click types a value, Alt+double-click returns
/// to 120; a click on its unit taps.
fn tempo(app: &mut CantusApp, ui: &mut Ui, well: Rect, s: &Style) {
    let k = s.k;
    let resp = ui.interact(well, Id::new("toolbar-tempo"), Sense::click_and_drag());
    let ur = Rect::from_min_max(
        Pos2::new(well.right() - unit_w(ui.ctx(), s) - 7.0 * k, well.top()),
        well.max,
    );
    let tap_r = ui.interact(ur, Id::new("toolbar-tap"), Sense::click());
    app.topbar.tempo_well = Some(well);
    let face = crate::views::owner_look::clock_face();
    let shown = super::sync::followed_tempo(app).unwrap_or_else(|| app.tempo_now()); // r33:sync
    let sp = WORDS.with(|v| {
        let mut v = v.borrow_mut();
        let value = &mut v.0;
        value.clear();
        let _ = write!(value, "{shown:.3}");
        let (whole, frac) = value.split_at(value.find('.').unwrap_or(value.len()));
        spans(ui.ctx(), well, ur.left(), s, face, whole, frac)
    });
    app.topbar.tempo_parts = super::Spots(sp.hits);
    // The part a gesture takes: the one a drag started on, else the one under the hand.
    if resp.drag_started() {
        let from = ui
            .input(|i| i.pointer.press_origin())
            .unwrap_or(well.center());
        let part = part_at(&sp.hits, from).unwrap_or(Part::Whole);
        app.topbar.tempo_drag = Some((part, app.tempo_point_now()));
        app.topbar.tempo_rest = 0.0;
    }
    let hover = resp.hover_pos().and_then(|pos| part_at(&sp.hits, pos));
    let part = app
        .topbar
        .tempo_drag
        .filter(|_| resp.dragged())
        .map(|(p, _)| p)
        .or(hover);
    // A gesture moves the point that governs the playhead by its own amount (review 2:
    // inside a ramp the value shown is the ramp's there, and writing it back moved the
    // ramp's start to it); the value shown is never written back.
    let mut by = 0.0;
    let mut grain = 1.0;
    if resp.dragged() {
        let p = part.unwrap_or(Part::Whole);
        let fine = if ui.input(|i| i.modifiers.shift) {
            FINE
        } else {
            1.0
        };
        grain = (p.step() / fine).max(0.001);
        by -= f64::from(resp.drag_delta().y / DRAG_PT) * p.step() / fine;
    } else if resp.hovered() || tap_r.hovered() {
        let n = notches(ui);
        if n != 0.0 {
            let acc = app.topbar.tempo_notches + n;
            let whole = acc.trunc();
            app.topbar.tempo_notches = acc - whole;
            let p = hover.unwrap_or(Part::Whole);
            grain = p.step();
            by = f64::from(whole) * p.step();
        }
    }
    // Whole steps of the part; what is left under one waits for the next frame.
    let total = app.topbar.tempo_rest + by;
    let steps = (total / grain + 1e-9 * total.signum()).trunc();
    let step = steps * grain;
    app.topbar.tempo_rest = if resp.dragged() { total - step } else { 0.0 };
    // While Link is followed a gesture moves the session's tempo (round 33). r33:sync
    let step = super::sync::take_tempo_gesture(app, step); // r33:sync
    let alt = ui.input(|i| i.modifiers.alt);
    if resp.double_clicked() && alt {
        app.topbar.tempo_rest = 0.0;
        let by = super::sync::take_tempo_gesture(app, 120.0 - app.tempo_point_now());
        if by != 0.0 {
            app.nudge_tempo_now(by, "tempo");
        }
        app.end_gesture();
    } else if step != 0.0 {
        app.nudge_tempo_now(step, "tempo");
    }
    // A double-click types a value (FL's way; the old double-click is Alt's now).
    let ask = resp.double_clicked() && !alt;
    let field = Rect::from_min_max(well.min, Pos2::new(ur.left(), well.max.y));
    let typed = crate::views::fx::controls::typed_after_ask(ui, &resp, ask, field, s, &|b| {
        let _ = write!(b, "{shown:.3}");
    });
    if let Some(want) = typed.as_deref().and_then(parse_typed) {
        let by = super::sync::take_tempo_gesture(app, want - app.tempo_point_now());
        if by != 0.0 {
            app.set_tempo_now(app.tempo_point_now() + by, "tempo-typed");
        }
        app.end_gesture();
    }
    if resp.drag_stopped() {
        app.topbar.tempo_rest = 0.0;
        app.topbar.tempo_drag = None;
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
    } else if let (true, Some((p, from))) = (resp.dragged(), app.topbar.tempo_drag) {
        // The pill: how much this drag has moved the tempo, at its part's decimals.
        let moved = app.tempo_point_now() - from;
        let d = p.decimals().max(if ui.input(|i| i.modifiers.shift) {
            (p.decimals() + 1).min(3)
        } else {
            0
        });
        hint::set(ui.ctx(), &t(p.key()), Caps::PARAM, true, |b| {
            write!(b, "{moved:+.d$}", d = d)
        });
    } else if st.hovered {
        let name = t(part.unwrap_or(Part::Whole).key());
        hint::set(ui.ctx(), &name, Caps::PARAM, false, |b| {
            write!(b, "{bpm:.3} {}", t("transport.bpm"))
        });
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
            p::tint(
                b,
                well,
                s,
                State {
                    hovered: tap_r.hovered(),
                    ..State::REST
                },
                s.t.highlight,
                0.2,
            );
            // The part under the hand (or the one dragged): a faint lift behind its
            // figures and a line of the accent under them (the board's 16 % and 1.5 pt).
            if let Some(p) = part.filter(|_| st.hovered || resp.dragged()) {
                let (a, z) = sp.glyphs[p as usize];
                let lift = Rect::from_min_max(
                    Pos2::new(a - 2.0 * k, well.top() + 4.0 * k),
                    Pos2::new(z + 2.0 * k, well.bottom() - 4.0 * k),
                );
                let fill = kit::color::mix(glass, s.t.highlight, 0.16);
                b.rrect(b.snap_rect(lift), s.r(3.0), kit::Fill::Solid(fill));
                let line = Rect::from_min_max(
                    Pos2::new(a, well.bottom() - 5.0 * k),
                    Pos2::new(z, well.bottom() - 3.5 * k),
                );
                let accent = kit::color::ensure_contrast(s.t.highlight, glass, 3.0);
                b.rrect(b.snap_rect(line), 0.75 * k, kit::Fill::Solid(accent));
            }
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
                let ww = sp.glyphs[0].1 - sp.glyphs[0].0;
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

/// Points of travel a drag on the metre takes for one step.
const METRE_PT: f32 = 8.0;

/// The metre `ts` stepped `by` on its numerator (part 0: 1 to 32) or its note value
/// (part 1: through 2, 4, 8 and 16).
pub fn metre_stepped(ts: TimeSignature, part: usize, by: i32) -> TimeSignature {
    if part == 0 {
        let n = (i32::from(ts.numerator) + by).clamp(1, 32);
        TimeSignature::new(n as u8, ts.denominator)
    } else {
        let i = NOTES.iter().position(|n| *n == ts.denominator).unwrap_or(1) as i32;
        let i = (i + by).clamp(0, NOTES.len() as i32 - 1) as usize;
        TimeSignature::new(ts.numerator, NOTES[i])
    }
}

/// The metre in a well (round 51, as the tempo): its numerator and its note value are each
/// their own control — underlined in the accent under the hand, a drag or the wheel steps
/// it, one undo step a gesture; a click opens the editor.
pub(super) fn metre_field(app: &mut CantusApp, ui: &mut Ui, well: Rect, s: &Style) {
    let k = s.k;
    let resp = ui.interact(well, Id::new("toolbar-metre"), Sense::click_and_drag());
    let open = egui::Popup::is_id_open(ui.ctx(), metre_popup());
    let ts = app.metre_now();
    let st = State::of(&resp, open);
    // Where the numerator and the note value are drawn: the words centred in the well.
    let (num_w, slash_w, all_w) = WORDS.with(|v| {
        let mut v = v.borrow_mut();
        let value = &mut v.1;
        value.clear();
        let _ = write!(value, "{}", ts.numerator);
        let n = p::measure(ui.ctx(), value, Role::Body, 12.0, s);
        value.push('/');
        let sl = p::measure(ui.ctx(), value, Role::Body, 12.0, s);
        value.clear();
        let _ = write!(value, "{ts}");
        (n, sl, p::measure(ui.ctx(), value, Role::Body, 12.0, s))
    });
    let x0 = well.center().x - 0.5 * all_w;
    let glyphs = [(x0, x0 + num_w), (x0 + slash_w, x0 + all_w)];
    let cut = 0.5 * (glyphs[0].1 + glyphs[1].0);
    let hits = [
        Rect::from_min_max(well.min, Pos2::new(cut, well.bottom())),
        Rect::from_min_max(Pos2::new(cut, well.top()), well.max),
    ];
    app.topbar.metre_parts = super::Spots(hits);
    if resp.drag_started() {
        let from = ui
            .input(|i| i.pointer.press_origin())
            .unwrap_or(well.center());
        app.topbar.metre_drag = Some((usize::from(from.x >= cut), 0.0));
    }
    let hover = resp.hover_pos().map(|pos| usize::from(pos.x >= cut));
    let part = app
        .topbar
        .metre_drag
        .filter(|_| resp.dragged())
        .map(|(p, _)| p)
        .or(hover);
    let mut by = 0;
    if resp.dragged() {
        if let Some((_, rest)) = app.topbar.metre_drag.as_mut() {
            *rest -= resp.drag_delta().y / METRE_PT;
            let whole = rest.trunc();
            *rest -= whole;
            by = whole as i32;
        }
    } else if resp.hovered() {
        let n = notches(ui);
        if n != 0.0 {
            let acc = app.topbar.tempo_notches + n;
            let whole = acc.trunc();
            app.topbar.tempo_notches = acc - whole;
            by = whole as i32;
        }
    }
    if by != 0 {
        let p = part.unwrap_or(0);
        let next = metre_stepped(ts, p, by);
        if next != ts {
            let at = app.engine.position();
            let cmd = cantus_core::tempo::edit::set_metre_at(app.project(), at, next);
            app.exec_merging(cmd, cantus_core::MergeKey::of(&("metre", p)));
        }
    }
    if resp.drag_stopped() {
        app.topbar.metre_drag = None;
        app.end_gesture();
    }
    let ts = app.metre_now();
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
            let key = if part == Some(1) {
                "tempo_digits.metre_note"
            } else {
                "tempo_digits.metre_beats"
            };
            hint::set_text(ui.ctx(), &t(key), value, caps);
        }
        with_brush(ui.painter(), |b| {
            b.register(well, "metre", kit::well::TOKENS, &[]);
            p::well(b, well, s, None);
            p::tint(b, well, s, st.lit(false), s.t.highlight, 0.2);
            if let Some(p) = part.filter(|_| st.hovered || resp.dragged()) {
                let (a, z) = glyphs[p];
                let line = Rect::from_min_max(
                    Pos2::new(a, well.bottom() - 5.0 * k),
                    Pos2::new(z, well.bottom() - 3.5 * k),
                );
                let accent = kit::color::ensure_contrast(s.t.highlight, s.t.well, 3.0);
                b.rrect(b.snap_rect(line), 0.75 * k, kit::Fill::Solid(accent));
            }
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
        .show_fit(|ui| {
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
