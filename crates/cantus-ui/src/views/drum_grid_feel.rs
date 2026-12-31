//! r47:drummer (ADR 0183 §7) — each row's feel beside a kit's keys: its swing and its
//! humanise as numbers (the owner's pick A, 2026-12-08), and the row's card a click on them
//! opens (the grid the swing bends, its amount, the humanise's timing and level, its
//! variation, a reset). One undo step a change (`Command::SetDrumFeel`), the whole track's
//! feel set at once; a folded piece's row speaks for every stroke it holds, an unfolded
//! piece's head for none.

use super::piano_roll::Axis;
use crate::app::CantusApp;
use crate::i18n::{t, tf};
use crate::kit::popup_fit::PopupFit as _; // r51:window — issue #6
use crate::kit::text::{self, Elide, Policy, Role, Src, Text};
use crate::kit::{self, Fill, State, Style};
use cantus_core::drumfeel::{self, DrumFeel, RowFeel, SwingGrid, STRAIGHT};
use cantus_core::{Command, TrackId};
use egui::{pos2, vec2, Align2, Pos2, Rect, Sense, Ui};

/// The column's width beside a kit's keys, and its swing cell's, in points (at 100 %).
pub const WIDTH: f32 = 176.0;
pub const SWING_W: f32 = 66.0;

/// The swings the card offers (%): straight, the light leans, a triplet's, a dotted note's.
pub const SWINGS: [u8; 7] = [50, 54, 58, 62, 66, 70, 75];
/// The humanise's timings (ms either way) and levels (% of a velocity, either way).
pub const TIMINGS: [u8; 7] = [0, 3, 6, 10, 15, 20, 30];
pub const LEVELS: [u8; 6] = [0, 5, 10, 20, 30, 50];
/// How many variations the card steps through (each a different, repeatable humanise).
pub const VARIATIONS: u32 = 99;

/// The column's width for this axis, in screen points: a kit's, else none.
pub fn width(axis: &Axis, s: &Style) -> f32 {
    if axis.pads() {
        s.s(WIDTH)
    } else {
        0.0
    }
}

/// The keys a lane's feel speaks for: its key, a folded piece's every stroke's, none for an
/// unfolded piece's head.
pub fn lane_keys(axis: &Axis, lane: usize) -> Vec<u8> {
    match axis.group(lane) {
        Some(g) => g.keys.clone(),
        None => vec![axis.pitch(lane)],
    }
}

/// A row's two cells' words: its swing («58 %»; the grid it bends is the card's) and its
/// humanise («6 ms · 10 %»); `None` where it is at its default.
pub fn words(row: Option<&RowFeel>) -> (Option<String>, Option<String>) {
    let Some(r) = row else {
        return (None, None);
    };
    let swing = (r.swing != STRAIGHT).then(|| format!("{} %", r.swing));
    let human = (r.timing_ms > 0 || r.level_pct > 0)
        .then(|| format!("{} ms · {} %", r.timing_ms, r.level_pct));
    (swing, human)
}

/// The column's two cells in a row's band.
fn cells(col: Rect, band: Rect, s: &Style) -> [Rect; 2] {
    let sw = s.s(SWING_W);
    let h = (band.height() - s.s(4.0)).clamp(s.s(12.0), s.s(20.0));
    let cell = |l: f32, r: f32| {
        Rect::from_center_size(
            pos2((l + r) * 0.5, band.center().y),
            vec2(r - l - s.s(6.0), h),
        )
    };
    [
        cell(col.left(), col.left() + sw),
        cell(col.left() + sw, col.right()),
    ]
}

/// The column's ground, its header (in the corner above it) and each shown row's numbers.
/// `rows` are the lanes on screen with their bands (the keys' own).
#[allow(clippy::too_many_arguments)]
pub fn paint(
    b: &mut kit::Brush,
    col: Rect,
    head: Rect,
    feel: Option<&DrumFeel>,
    axis: &Axis,
    rows: &[(usize, Rect)],
    hover: Option<Pos2>,
    open: Option<usize>,
    s: &Style,
) {
    let room = crate::views::room::Room::of(&s.t);
    b.rect(col, Fill::Solid(s.t.panel));
    b.rect(head, Fill::Solid(room.surface));
    b.vline(col.left(), head.top(), col.bottom(), 1.0, s.t.edge);
    b.hline(head.left(), head.right(), head.bottom(), 1.0, s.t.edge);
    let sw = s.s(SWING_W);
    for (k, key) in ["drummer.row.swing", "drummer.row.humanise"]
        .iter()
        .enumerate()
    {
        let (l, r) = if k == 0 {
            (head.left(), head.left() + sw)
        } else {
            (head.left() + sw, head.right())
        };
        let cell = Rect::from_min_max(
            pos2(l + s.s(2.0), head.bottom() - s.s(22.0)),
            pos2(r - s.s(2.0), head.bottom()),
        );
        let tx = Text::key(key, Role::Micro, room.ink3)
            .caps(false)
            .align(Align2::CENTER_CENTER)
            .policy(Policy::Elide(Elide::End));
        let _ = text::paint(b, cell, &tx, s.tk());
    }
    let none = t("drummer.row.none");
    for (lane, band) in rows {
        b.hline(col.left(), col.right(), band.bottom(), 1.0, s.t.grid);
        let keys = lane_keys(axis, *lane);
        let Some(first) = keys.first() else {
            continue; // an unfolded piece's head: its strokes have their own rows
        };
        if band.height() < s.s(11.0) {
            continue;
        }
        let (sw_w, hu_w) = words(feel.and_then(|f| f.row(*first)));
        let lit = hover.is_some_and(|p| band.contains(p)) || open == Some(*lane);
        for (cell, w) in cells(col, *band, s).into_iter().zip([sw_w, hu_w]) {
            let st = match (lit, w.is_some()) {
                (true, true) => State {
                    lit: true,
                    ..State::HOVER
                },
                (true, false) => State::HOVER,
                (false, true) => State::LIT,
                (false, false) => State::REST,
            };
            kit::well::readout(b, cell, s, st, w.as_deref().unwrap_or(&none), true);
        }
    }
}

/// A click on a row's numbers opens its card; what the card changes is one undo step.
pub fn input(
    app: &mut CantusApp,
    ui: &mut Ui,
    axis: &Axis,
    col: Rect,
    rows: &[(usize, Rect)],
    track: TrackId,
) {
    for (lane, band) in rows {
        let keys = lane_keys(axis, *lane);
        if keys.is_empty() || band.height() < Style::current().s(11.0) {
            continue;
        }
        let area = Rect::from_min_max(
            pos2(col.left(), band.top()),
            pos2(col.right(), band.bottom()),
        );
        let id = ui.id().with(("drummer-row-feel", track.0, *lane));
        let resp = ui.interact(area, id, Sense::click());
        let resp = super::hint::said_with(resp, || t("drummer.row.tip"));
        let name = axis.name(*lane);
        let popup = egui::Popup::menu(&resp)
            .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
            .frame(card_frame());
        let shown = popup.show_fit(|ui| card(app, ui, track, &keys, &name));
        if shown.is_some() {
            ui.ctx()
                .data_mut(|d| d.insert_temp(egui::Id::new(OPEN_ROW), *lane));
        }
    }
}

/// The lane whose card was open last frame (its numbers stay lit), in temporary memory.
pub const OPEN_ROW: &str = "drummer-row-feel-open";

/// The lane whose card is open, taken (so a closed card leaves none lit next frame).
pub fn take_open(ctx: &egui::Context) -> Option<usize> {
    ctx.data_mut(|d| d.remove_temp::<usize>(egui::Id::new(OPEN_ROW)))
}

/// The cards' frame: the menu's, with a card's margin.
pub fn card_frame() -> egui::Frame {
    let s = Style::current();
    crate::views::clips_chrome::menu_frame().inner_margin(egui::Margin::same(s.s(10.0) as i8))
}

/// A card's title.
pub fn title(ui: &mut Ui, words: &str, w: f32) {
    let s = Style::current();
    let (r, _) = ui.allocate_exact_size(vec2(w * s.k, s.s(24.0)), Sense::hover());
    kit::with_brush(ui.painter(), |b| {
        let tx = Text::new(words, Role::Section, s.t.menu_text)
            .caps(false)
            .align(Align2::LEFT_CENTER)
            .policy(Policy::Elide(Elide::End));
        let _ = text::paint(b, r, &tx, s.tk());
    });
}

/// A card row's caption, at the left of its control.
pub fn caption(ui: &mut Ui, key: &str, w: f32) {
    let s = Style::current();
    let (r, _) = ui.allocate_exact_size(vec2(w * s.k, s.s(24.0)), Sense::hover());
    kit::with_brush(ui.painter(), |b| {
        let tx = Text::key(key, Role::Label, s.t.text_dim)
            .caps(false)
            .align(Align2::LEFT_CENTER)
            .policy(Policy::Abbreviate);
        let _ = text::paint(b, r, &tx, s.tk());
    });
}

/// A card's closing words, wrapped to its width.
pub fn note(ui: &mut Ui, key: &str, w: f32) {
    let s = Style::current();
    crate::views::workspace_settings::wrapped(ui, &t(key), Role::Label, s.t.text_dim, w * s.k);
}

/// A value's place among `presets`, or none lit when it is not one of them (a value an
/// assistant set: the column says it exactly).
fn place<T: PartialEq>(presets: &[T], v: &T) -> usize {
    presets.iter().position(|p| p == v).unwrap_or(usize::MAX)
}

/// The labels of a row of numbers with their unit.
fn labels(values: &[u8], unit: &str) -> Vec<String> {
    values.iter().map(|v| format!("{v} {unit}")).collect()
}

const CAP_W: f32 = 92.0;
const CARD_W: f32 = 320.0;

/// The row's card: what it changes is set at once, one undo step a click.
fn card(app: &mut CantusApp, ui: &mut Ui, track: TrackId, keys: &[u8], name: &str) {
    let key = keys[0];
    let now = drumfeel::feel_of(app.project(), track)
        .and_then(|f| f.row(key).copied())
        .unwrap_or_else(|| RowFeel::new(key));
    let mut row = now;
    title(
        ui,
        &tf("drummer.row.title", &[("row", &name)]),
        CAP_W + CARD_W,
    );
    ui.horizontal(|ui| {
        caption(ui, "drummer.row.swing_grid", CAP_W);
        let mut sel = usize::from(row.grid == SwingGrid::Sixteenths);
        let l = [
            Src::Key("drummer.row.eighths"),
            Src::Key("drummer.row.sixteenths"),
        ];
        if kit::widgets::segmented(ui, &mut sel, &l, &t("drummer.row.swing_grid"), CARD_W).changed()
        {
            row.grid = if sel == 0 {
                SwingGrid::Eighths
            } else {
                SwingGrid::Sixteenths
            };
        }
    });
    ui.horizontal(|ui| {
        caption(ui, "drummer.row.swing", CAP_W);
        let words = labels(&SWINGS, "%");
        let l: Vec<Src<'_>> = words.iter().map(|w| Src::Str(w)).collect();
        let mut sel = place(&SWINGS, &row.swing);
        if kit::widgets::segmented(ui, &mut sel, &l, &t("drummer.row.swing"), CARD_W).changed() {
            row.swing = SWINGS[sel];
        }
    });
    ui.horizontal(|ui| {
        caption(ui, "drummer.row.timing", CAP_W);
        let words = labels(&TIMINGS, "ms");
        let l: Vec<Src<'_>> = words.iter().map(|w| Src::Str(w)).collect();
        let mut sel = place(&TIMINGS, &row.timing_ms);
        if kit::widgets::segmented(ui, &mut sel, &l, &t("drummer.row.timing"), CARD_W).changed() {
            row.timing_ms = TIMINGS[sel];
        }
    });
    ui.horizontal(|ui| {
        caption(ui, "drummer.row.level", CAP_W);
        let words = labels(&LEVELS, "%");
        let l: Vec<Src<'_>> = words.iter().map(|w| Src::Str(w)).collect();
        let mut sel = place(&LEVELS, &row.level_pct);
        if kit::widgets::segmented(ui, &mut sel, &l, &t("drummer.row.level"), CARD_W).changed() {
            row.level_pct = LEVELS[sel];
        }
    });
    ui.horizontal(|ui| {
        caption(ui, "drummer.row.seed", CAP_W);
        let shown = (row.seed % VARIATIONS + 1).to_string();
        let (_, c) =
            kit::widgets::menu_field(ui, &shown, true, false, &t("drummer.row.seed"), 90.0);
        // The field itself steps on as its › does: there is no list to open.
        if c.next || c.open {
            row.seed = (row.seed + 1) % VARIATIONS;
        } else if c.prev {
            row.seed = (row.seed + VARIATIONS - 1) % VARIATIONS;
        }
        ui.add_space(Style::current().s(12.0));
        let reset = crate::views::workspace_widgets::button(
            ui,
            Src::Key("drummer.row.reset"),
            0.0,
            !now.is_still(),
        );
        if reset.clicked() {
            row = now.stilled(); // r48:kits — its M and S stay
        }
    });
    note(ui, "drummer.row.seed_tip", CAP_W + CARD_W);
    if row != now {
        set_rows(app, track, keys, row);
    }
}

/// Every key of `keys` given `row`'s feel, the track's feel set whole: one undo step.
pub fn set_rows(app: &mut CantusApp, track: TrackId, keys: &[u8], row: RowFeel) -> bool {
    let mut f = drumfeel::feel_of(app.project(), track)
        .cloned()
        .unwrap_or_else(|| DrumFeel::new(track));
    for k in keys {
        // Each key keeps its own M and S (ADR 0189).
        let own = f.row(*k).copied().unwrap_or_else(|| RowFeel::new(*k));
        f = f.with_row(RowFeel {
            key: *k,
            mute: own.mute,
            solo: own.solo,
            ..row
        });
    }
    let feel = (!f.is_empty()).then(|| Box::new(f));
    app.exec(Command::SetDrumFeel { track, feel })
}
