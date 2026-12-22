//! The record options (ADR 0025): a popover hanging from the ▾ beside the transport's
//! record key (or a right-click on the key itself), in the inspector's row grammar —
//! label | control rows under a section band:
//!
//! - **Count-in**: off, 1, 2 or 4 bars — the transport starts that many bars early with
//!   the click, and the take begins where the playhead was.
//! - **Punch**: on/off, and *set punch from selection*; the range is the red brace in the
//!   ruler.
//! - **Loop takes**: each pass of the loop becomes a take.
//! - **Take mode**: Stack, Replace, Overdub (notes).
//! - The click — when it sounds, its level, its voice and accent — is the metronome's, in the
//!   top bar's metronome group (round 28, ADR 0052).
//!
//! While recording, the clock shows the take's elapsed time beside a pulsing lamp
//! ([`paint_elapsed`]).

use crate::app::CantusApp;
use crate::kit::band;
use crate::kit::cap::{self, KeyFace};
use crate::kit::color::{shade, with_alpha};
use crate::kit::glyph::{self, Glyph};
use crate::kit::hint::{self, Caps};
use crate::kit::text::{self, Elide, Policy, Role, Src, Text};
use crate::kit::{self, well, with_brush, Brush, Fill, State, Style};
use cantus_core::audio::TakeMode;
use egui::{pos2, vec2, Align2, Id, Rect, Sense, Ui};
use std::cell::RefCell;
use std::fmt::Write as _;

thread_local! {
    static WORDS: RefCell<String> = RefCell::new(String::with_capacity(24));
}

/// The ▾ key's width at 100 %.
pub const KEY_W: f32 = 14.0;
/// The label column of the popover.
const LABEL_W: f32 = 92.0;
/// The control column.
pub(crate) const CONTROL_W: f32 = 240.0;

fn popup_id() -> Id {
    Id::new("transport-record-options")
}

/// The ▾ beside the record key, `rect` tall; a click (or a right-click on the record key,
/// `record`) opens the options under it.
pub fn key(app: &mut CantusApp, ui: &mut Ui, rect: Rect, record: &egui::Response, s: &Style) {
    let resp = ui.interact(rect, Id::new("toolbar-record-options"), Sense::click());
    let open = egui::Popup::is_id_open(ui.ctx(), popup_id());
    let st = State::of(&resp, open);
    with_brush(ui.painter(), |b| {
        cap::toolbar_key(b, rect, s, st, KeyFace::Text(""));
        let g = Rect::from_center_size(rect.center(), vec2(8.0 * s.k, 8.0 * s.k));
        glyph::paint(
            b,
            g,
            Glyph::Down,
            if open {
                s.t.highlight_glyph
            } else {
                s.t.text_dim
            },
        );
    });
    if resp.hovered() {
        hint::set_text(
            ui.ctx(),
            kit_word("rec.options"),
            "",
            Caps {
                menu: true,
                ..Caps::NONE
            },
        );
    }
    let toggle = resp.clicked() || record.secondary_clicked();
    if !open && !toggle {
        // Closed: nothing is built (the bar at rest allocates nothing).
        return;
    }
    let anchor = resp.union(record.clone());
    egui::Popup::from_response(&anchor)
        .id(popup_id())
        .open_memory(toggle.then_some(egui::SetOpenCommand::Toggle))
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .frame(frame_for(s))
        .gap(4.0)
        .show(|ui| body(app, ui));
}

/// The options opened from the record key alone (round 39, `dir-a`'s top bar has no ▾ beside
/// it): a right-click on `record` opens or closes them under it. // r39:el-topbar
pub fn popover(app: &mut CantusApp, ui: &mut Ui, record: &egui::Response, s: &Style) {
    let open = egui::Popup::is_id_open(ui.ctx(), popup_id());
    let toggle = record.secondary_clicked();
    if !open && !toggle {
        return;
    }
    egui::Popup::from_response(record)
        .id(popup_id())
        .open_memory(toggle.then_some(egui::SetOpenCommand::Toggle))
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .frame(frame_for(s))
        .gap(4.0)
        .show(|ui| body(app, ui));
}

fn kit_word(key: &'static str) -> &'static str {
    crate::views::clips_chrome::word(key)
}

/// The popovers' frame: the record options, the metronome's and the metre's (ADR 0052).
pub(crate) fn frame_for(s: &Style) -> egui::Frame {
    egui::Frame::NONE
        .fill(s.t.panel)
        .stroke(egui::Stroke::new(1.0, shade(s.t.panel, -0.28)))
        .corner_radius(egui::CornerRadius::same(s.r(4.0).round() as u8))
        .inner_margin(egui::Margin::same(6))
        .shadow(crate::design::overlay_shadow(&crate::theme::p()))
}

/// A row's label, right-aligned in the label column.
pub(crate) fn label(ui: &mut Ui, key: &'static str, s: &Style) {
    let (r, _) = ui.allocate_exact_size(vec2(LABEL_W * s.k, s.d(24.0)), Sense::hover());
    with_brush(ui.painter(), |b| {
        let t = Text::key(key, Role::Body, s.t.text_dim)
            .align(Align2::RIGHT_CENTER)
            .policy(Policy::Abbreviate);
        let _ = text::paint(b, r.shrink2(vec2(4.0 * s.k, 0.0)), &t, s.tk());
    });
}

pub(crate) fn band_row(ui: &mut Ui, key: &'static str, s: &Style) {
    band_row_src(ui, Src::Key(key), s);
}

/// [`band_row`] with its words given.
pub(crate) fn band_row_src(ui: &mut Ui, title: Src<'_>, s: &Style) {
    let w = (LABEL_W + CONTROL_W + 8.0) * s.k;
    let (r, _) = ui.allocate_exact_size(vec2(w, s.s(band::BAND)), Sense::hover());
    with_brush(ui.painter(), |b| {
        band::section(b, r, s, State::REST, title, None, false);
    });
}

/// The popover's rows.
fn body(app: &mut CantusApp, ui: &mut Ui) {
    let s = Style::current();
    ui.spacing_mut().item_spacing = vec2(4.0 * s.k, 3.0 * s.k);
    let mut rs = app.project().recording.clone();
    let before = rs.clone();
    band_row(ui, "rec.options", &s);
    // r51:w-editors — the dialog pattern (board W14): one sentence of what these decide.
    // r51 integration: kit::dialog's lead sentence
    sentence(ui, "rec51.sentence", &s);

    ui.horizontal(|ui| {
        label(ui, "rec.count_in", &s);
        let mut i = match rs.count_in_bars {
            0 => 0,
            1 => 1,
            2 => 2,
            _ => 3,
        };
        let labels = [
            Src::Key("rec.opt.off"),
            Src::Key("rec.opt.bar1"),
            Src::Key("rec.opt.bar2"),
            Src::Key("rec.opt.bar4"),
        ];
        if kit::widgets::segmented(ui, &mut i, &labels, kit_word("rec.count_in"), CONTROL_W)
            .changed()
        {
            rs.count_in_bars = [0, 1, 2, 4][i];
        }
    });
    ui.horizontal(|ui| {
        label(ui, "rec.punch", &s);
        let mut on = rs.punch_enabled;
        if kit::widgets::led_button(
            ui,
            &mut on,
            Src::Key("rec.punch_on"),
            kit_word("rec.punch"),
            90.0,
        )
        .changed()
        {
            rs.punch_enabled = on;
            if on && rs.punch.is_none() {
                rs.punch = app
                    .time_selection
                    .map(|(a, b)| cantus_core::LoopRegion { start: a, end: b });
            }
        }
        let from = kit::widgets::readout(
            ui,
            kit_word("rec.from_selection"),
            false,
            kit_word("rec.punch_from_selection"),
            (CONTROL_W - 94.0).max(60.0),
        );
        if from.clicked() {
            if let Some((a, b)) = app.time_selection {
                rs.punch = Some(cantus_core::LoopRegion { start: a, end: b });
                rs.punch_enabled = true;
            } else {
                app.set_status(crate::i18n::t("rec.no_selection"));
            }
        }
    });
    ui.horizontal(|ui| {
        label(ui, "rec.loop_takes", &s);
        let mut on = rs.loop_takes;
        if kit::widgets::led_button(
            ui,
            &mut on,
            Src::Key("rec.loop_takes_on"),
            kit_word("rec.loop_takes"),
            90.0,
        )
        .changed()
        {
            rs.loop_takes = on;
        }
    });
    // The parameters moved while recording, as automation clips (ADR 0057).
    ui.horizontal(|ui| {
        label(ui, "mods.rec.automation", &s);
        let mut on = rs.record_automation;
        if kit::widgets::led_button(
            ui,
            &mut on,
            Src::Key("mods.rec.automation_on"),
            kit_word("mods.rec.automation"),
            90.0,
        )
        .changed()
        {
            rs.record_automation = on;
        }
    });
    // r51:w-editors — the take mode as choice cards, each with what it does, the
    // recommended one marked (the dialog pattern's cards).
    // r51 integration: kit::dialog choice cards
    let modes = [TakeMode::Stack, TakeMode::Replace, TakeMode::Overdub];
    for m in modes {
        if choice_card(ui, m, rs.take_mode == m, m == TakeMode::Stack, &s) {
            rs.take_mode = m;
        }
    }
    if rs != before {
        app.set_record_settings(rs);
    }
    // r51:w-editors — the rest folded under «Details» (the dialog pattern).
    // r51 integration: kit::dialog details fold
    if details(ui, &s) {
        // Low-latency monitoring (round 29, ADR 0064 §4).
        super::freeze_monitor::popover_rows(app, ui, CONTROL_W);
    }
    if ui.input(|i| i.pointer.any_released()) {
        app.end_gesture();
    }
}

/// r51:w-editors — the popover's one sentence, in ink 2, the width of its rows.
fn sentence(ui: &mut Ui, key: &'static str, s: &Style) {
    let w = (LABEL_W + CONTROL_W + 8.0) * s.k;
    let (r, _) = ui.allocate_exact_size(vec2(w, s.d(22.0)), Sense::hover());
    with_brush(ui.painter(), |b| {
        let t = Text::key(key, Role::Label, s.t.text_dim)
            .align(Align2::LEFT_CENTER)
            .policy(Policy::Elide(Elide::End));
        let _ = text::paint(b, r.shrink2(vec2(6.0 * s.k, 0.0)), &t, s.tk());
    });
}

/// r51:w-editors — a take mode as a choice card: a radio, its name, «Recommended» on the one
/// Cantus suggests, what it does under it; the chosen one ringed in the accent. Returns
/// whether it was clicked.
fn choice_card(ui: &mut Ui, mode: TakeMode, on: bool, recommended: bool, s: &Style) -> bool {
    let k = s.k;
    let w = (LABEL_W + CONTROL_W + 8.0) * k;
    let (r, resp) = ui.allocate_exact_size(vec2(w, 40.0 * k), Sense::click());
    let r = r.shrink2(vec2(4.0 * k, 1.0 * k));
    let hot = resp.hovered();
    with_brush(ui.painter(), |b| {
        b.register(r, "rec_choice", &[kit::Tok::Panel, kit::Tok::Text], &[]);
        let ground = if on {
            kit::color::mix(s.t.panel, s.t.highlight, 0.10)
        } else if hot {
            kit::color::mix(s.t.panel, s.t.text, 0.05)
        } else {
            kit::color::mix(s.t.panel, s.t.text, 0.03)
        };
        b.rrect(b.snap_rect(r), s.r(5.0), Fill::Solid(ground));
        if on {
            let ring = kit::color::ensure_contrast(s.t.highlight, s.t.panel, 3.0);
            b.rrect_stroke(b.snap_rect(r), s.r(5.0), (1.2 * k).max(b.px()), ring);
        }
        // The radio.
        let c = pos2(r.left() + 14.0 * k, r.top() + 13.0 * k);
        let ink = kit::color::ensure_contrast(s.t.text_dim, ground, 3.0);
        b.circle_stroke(
            c,
            5.5 * k,
            (1.2 * k).max(b.px()),
            if on { s.t.highlight } else { ink },
        );
        if on {
            b.circle(c, 3.0 * k, Fill::Solid(s.t.highlight));
        }
        let x = r.left() + 26.0 * k;
        let name = Text::key(
            crate::record_session::take_mode_key(mode),
            Role::Control,
            s.t.text,
        )
        .align(Align2::LEFT_CENTER);
        let nr = Rect::from_min_max(
            pos2(x, r.top() + 4.0 * k),
            pos2(r.right() - 8.0 * k, r.top() + 22.0 * k),
        );
        let _ = text::paint(b, nr, &name, s.tk());
        if recommended {
            let tag = Text::key("rec51.recommended", Role::Label, s.t.text)
                .caps(false)
                .align(Align2::CENTER_CENTER);
            let tw = text::measure(b.ctx(), &tag, s.tk()).x + 14.0 * k;
            let tr = Rect::from_min_size(
                pos2(r.right() - 8.0 * k - tw, r.top() + 5.0 * k),
                vec2(tw, 16.0 * k),
            );
            b.rrect(
                b.snap_rect(tr),
                8.0 * k,
                Fill::Solid(kit::color::mix(ground, s.t.highlight, 0.22)),
            );
            let _ = text::paint(b, tr, &tag, s.tk());
        }
        let what = Text::key(take_mode_line(mode), Role::Label, ink)
            .caps(false)
            .align(Align2::LEFT_CENTER)
            .policy(Policy::Elide(Elide::End));
        let wr = Rect::from_min_max(
            pos2(x, r.top() + 21.0 * k),
            pos2(r.right() - 8.0 * k, r.bottom() - 3.0 * k),
        );
        let _ = text::paint(b, wr, &what, s.tk());
    });
    if hot {
        let tip = crate::i18n::t(take_mode_line(mode));
        hint::set_text(ui.ctx(), &tip, "", Caps::NONE);
    }
    resp.clicked()
}

/// What a take mode does, in a line.
fn take_mode_line(mode: TakeMode) -> &'static str {
    match mode {
        TakeMode::Stack => "rec51.stack_line",
        TakeMode::Replace => "rec51.replace_line",
        TakeMode::Overdub => "rec51.overdub_line",
    }
}

/// r51:w-editors — «› Details», folded: a click opens what is used less (low-latency
/// monitoring). Returns whether it is open.
fn details(ui: &mut Ui, s: &Style) -> bool {
    let id = Id::new("rec-options-details");
    let open = ui.data(|d| d.get_temp::<bool>(id)).unwrap_or(false);
    let w = (LABEL_W + CONTROL_W + 8.0) * s.k;
    let (r, resp) = ui.allocate_exact_size(vec2(w, s.d(22.0)), Sense::click());
    with_brush(ui.painter(), |b| {
        let ink = if resp.hovered() {
            s.t.text
        } else {
            s.t.text_dim
        };
        let c = pos2(r.left() + 10.0 * s.k, r.center().y);
        let g = Rect::from_center_size(c, vec2(9.0, 9.0) * s.k);
        glyph::paint(b, g, if open { Glyph::Down } else { Glyph::Next }, ink);
        let t = Text::key("rec51.details", Role::Label, ink).align(Align2::LEFT_CENTER);
        let tr = Rect::from_min_max(pos2(r.left() + 20.0 * s.k, r.top()), r.max);
        let _ = text::paint(b, tr, &t, s.tk());
    });
    if resp.clicked() {
        ui.data_mut(|d| d.insert_temp(id, !open));
    }
    open
}

/// The click's level: a value in a well, dragged (200 pt for −24…+6 dB, Shift for fine),
/// double-click for 0 dB.
pub(crate) fn level(ui: &mut Ui, db: f32, s: &Style) -> (f32, bool) {
    let (r, resp) = ui.allocate_exact_size(vec2(90.0 * s.k, s.d(22.0)), Sense::click_and_drag());
    let mut v = db;
    // r39:el-topbar — the drag is summed unrounded while it lasts (the bar's own level did
    // this, review 1: a slow fine drag was rounded away each frame); the level lives here
    // now, in the metronome's options and the More panel.
    let raw_id = resp.id.with("raw");
    if resp.drag_started() {
        ui.data_mut(|d| d.insert_temp(raw_id, db));
    }
    if resp.dragged() {
        let fine = if ui.input(|i| i.modifiers.shift) {
            0.2
        } else {
            1.0
        };
        let d = resp.drag_delta();
        let raw = (ui.data(|d| d.get_temp::<f32>(raw_id)).unwrap_or(db)
            + (d.x - d.y) * fine * 30.0 / 200.0)
            .clamp(-24.0, 6.0);
        ui.data_mut(|d| d.insert_temp(raw_id, raw));
        v = raw;
    }
    if resp.double_clicked() {
        v = 0.0;
    }
    v = (v * 10.0).round() / 10.0;
    if resp.hovered() || resp.dragged() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
    }
    let st = State::of(&resp, false);
    WORDS.with(|w| {
        let mut w = w.borrow_mut();
        w.clear();
        if v < 0.0 {
            let _ = write!(w, "\u{2212}{:.1} dB", -v);
        } else {
            let _ = write!(w, "+{v:.1} dB");
        }
        if st.hovered || resp.dragged() {
            hint::set_text(ui.ctx(), kit_word("rec.click_level"), &w, Caps::PARAM);
        }
        with_brush(ui.painter(), |b| well::readout(b, r, s, st, &w, true));
    });
    (v, resp.drag_stopped() || resp.double_clicked())
}

/// While a pass runs, in the clock's side panel: a pulsing lamp and the take's elapsed
/// time (the count-in counts down as "−1.2"), and a warning glyph when the last pass lost
/// frames.
pub fn paint_elapsed(b: &mut Brush, app: &CantusApp, rect: Rect, s: &Style) {
    let t = &s.t;
    let k = s.k;
    let Some(live) = app.rec.pass.as_ref() else {
        if app.rec.dropped > 0 {
            let g = Rect::from_center_size(
                pos2(rect.right() - 8.0 * k, rect.center().y),
                vec2(11.0 * k, 11.0 * k),
            );
            glyph::paint(b, g, Glyph::Warning, t.danger);
        }
        return;
    };
    // The pulsing lamp at the left — or, once frames were lost, the warning in its place,
    // so the time keeps its room (review 2: beside it, the warning cut the time).
    let c = pos2(rect.left() + 6.0 * k, rect.center().y);
    if app.rec.dropped > 0 {
        let g = Rect::from_center_size(c, vec2(11.0 * k, 11.0 * k));
        glyph::paint(b, g, Glyph::Warning, t.danger);
    } else {
        let now = b.ctx().input(|i| i.time) as f32;
        let pulse = 0.55 + 0.45 * (now * 4.0).sin().abs();
        b.circle(c, 4.0 * k, Fill::Solid(with_alpha(t.danger, pulse)));
    }
    let pos = app.engine.position();
    let start = live.plan.record_start;
    WORDS.with(|w| {
        let mut w = w.borrow_mut();
        w.clear();
        if pos < start {
            // Counting in: the bars and beats left.
            let left = start - pos;
            // The beats of the metre counted in (ADR 0060: the bar before the take's).
            let beat = crate::views::bars::map(app.project()).beat_len_at(pos);
            let beats = (left.0 as f64 / beat.0.max(1) as f64).ceil() as i64;
            let _ = write!(w, "\u{2212}{beats}");
        } else {
            let secs = crate::views::bars::seconds_between(app.project(), start, pos.max(start));
            let _ = write!(w, "{}:{:04.1}", (secs / 60.0) as i64, secs % 60.0);
        }
        let tr = Rect::from_min_max(pos2(c.x + 7.0 * k, rect.top()), rect.max);
        // From ten minutes on the time steps down a size rather than be cut.
        let role =
            super::transport::clock::fitting(b.ctx(), s, &w, tr.width(), Role::Value, Role::Label);
        let tx = Text::new(&w, role, t.danger)
            .align(Align2::RIGHT_CENTER)
            .policy(Policy::Elide(Elide::End));
        let _ = text::paint(b, tr, &tx, s.tk());
    });
}

/// Open the record options (the screenshots, a test).
pub fn open(ctx: &egui::Context) {
    egui::Popup::open_id(ctx, popup_id());
}
