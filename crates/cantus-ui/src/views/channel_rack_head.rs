//! The rack's head (round 48, ADR 0187; idea RA5): the pattern and its settings as label
//! and value, nine points apart, twenty to the next; a box and an arrow round the one under
//! the pointer, none at rest. What does not fit in one line goes on to another.

use super::calm::{self, Scene};
use super::{chrome, row_knob, Pattern, Unit};
use crate::app::CantusApp;
use crate::i18n::{t, tf};
use crate::kit::hint::{self, Caps};
use crate::kit::menu::Item;
use crate::kit::popup_fit::PopupFit as _; // r51:window — issue #6
use crate::kit::text::{self, Elide, Policy, Role, Src, Text};
use crate::kit::{self, Brush, Fill, Style, Tok};
use crate::views::GRIDS;
use cantus_core::{ClipId, Command, GrooveSource, MergeKey, SwingGrid, TrackId};
use egui::{pos2, vec2, Align2, Color32, Rect, Sense};

/// The head's height at 100 % with one line, and what each other adds.
pub(super) const H: f32 = 34.0;
const LINE: f32 = 26.0;
/// From the edge to the first label; a label to its value; a unit to the next.
const EDGE: f32 = 12.0;
const GAP: f32 = 9.0;
const UNITS: f32 = 20.0;
/// What the arrow of a unit under the pointer takes.
const ARROW: f32 = 14.0;
/// The swing knob's side.
const KNOB: f32 = 18.0;

fn label_text(words: &str, ink: Color32) -> Text<'_> {
    Text::new(words, Role::Label, ink).align(Align2::LEFT_CENTER)
}

fn value_text(words: &str, ink: Color32) -> Text<'_> {
    Text::new(words, Role::Control, ink)
        .align(Align2::LEFT_CENTER)
        .policy(Policy::Elide(Elide::End))
}

/// How wide a unit is, in points (`arrow`: with its arrow).
pub(super) fn unit_width(
    ctx: &egui::Context,
    label: &str,
    value: &str,
    arrow: bool,
    s: &Style,
) -> f32 {
    let ink = s.t.text;
    let a = text::measure(ctx, &label_text(label, ink), s.tk()).x;
    let b = text::measure(ctx, &value_text(value, ink), s.tk()).x;
    (a + s.s(GAP) + b + if arrow { s.s(ARROW) } else { 0.0 }).ceil() + 1.0
}

/// A unit in `r`: its label, its value; under the pointer its box (four points round it)
/// and, where it opens a list, its arrow. `inks`: the label's and the value's.
pub(super) fn unit(
    b: &mut Brush,
    r: Rect,
    (label, value): (&str, &str),
    hovered: bool,
    menu: bool,
    inks: (Color32, Color32),
    s: &Style,
) {
    if hovered {
        let box_ = b.snap_rect(r.expand2(vec2(s.s(4.0), 0.0)));
        b.rrect(box_, s.r(3.0), Fill::Solid(s.t.well));
        let d = kit::desk_tokens::of(&s.t);
        b.rrect_stroke(
            box_.shrink(0.5 * b.px()),
            s.r(3.0),
            b.px(),
            d.mini_panel_arc_hover,
        );
    }
    let a = label_text(label, inks.0);
    let w = text::measure(b.ctx(), &a, s.tk()).x;
    let _ = text::paint(b, r, &a, s.tk());
    let left = r.left() + w + s.s(GAP);
    let right = r.right() - if menu { s.s(ARROW) } else { 0.0 };
    let v = value_text(value, inks.1);
    let at = Rect::from_min_max(pos2(left, r.top()), pos2(right.max(left), r.bottom()));
    let _ = text::paint(b, at, &v, s.tk());
    if menu && hovered {
        let c = pos2(r.right() - s.s(5.0), r.center().y);
        calm::arrow(b, c, true, inks.1, s);
    }
}

/// The head's parts, in their order.
const PATTERN: usize = 0;
const GRID: usize = 1;
const VELOCITY: usize = 2;
const GROOVE: usize = 3;
const SWING: usize = 4;
const STEPS: usize = 5;

const LABELS: [&str; 6] = [
    "rack_look.pattern",
    "arrangement.grid",
    "rack_look.velocity",
    "rack_look.groove",
    "rack_look.swing",
    "rack_look.count",
];

/// How much of a swing the pattern has, of a hundred: a built-in swing's own amount, or
/// how much of a groove's timing is played.
pub(super) fn swing_of(groove: Option<cantus_core::ClipGroove>) -> f32 {
    match groove {
        None => 0.0,
        Some(g) => match g.source {
            GrooveSource::Swing { percent, .. } => {
                (f32::from(percent.saturating_sub(50)) * 4.0 * g.timing).clamp(0.0, 100.0)
            }
            GrooveSource::Pool { .. } => (g.timing * 100.0).clamp(0.0, 100.0),
        },
    }
}

/// The groove with a swing of `amount` of a hundred: how much of a pool's groove is
/// played; else a built-in swing, or none at nought.
pub(super) fn with_swing(
    groove: Option<cantus_core::ClipGroove>,
    amount: f32,
    grid: SwingGrid,
) -> Option<cantus_core::ClipGroove> {
    let amount = amount.clamp(0.0, 100.0);
    if let Some(mut g) = groove {
        if matches!(g.source, GrooveSource::Pool { .. }) {
            g.timing = amount / 100.0;
            return Some(g);
        }
    }
    let percent = 50 + (amount / 4.0).round() as u8;
    let fresh = grid;
    let grid = match groove.map(|g| g.source) {
        Some(GrooveSource::Swing { grid, .. }) => grid,
        _ => grid,
    };
    // r48:kits — at nought only the timing goes: a groove with accents, lengths or a grid
    // of its own keeps them, straight.
    let kept = groove.is_some_and(|g| g.velocity != 0.0 || g.length != 0.0 || grid != fresh);
    if percent == 50 && !kept {
        return None;
    }
    let mut g = cantus_core::ClipGroove::new(GrooveSource::Swing { grid, percent });
    if let Some(was) = groove {
        (g.velocity, g.length) = (was.velocity, was.length);
    }
    Some(g)
}

/// The amount a press of a key takes the swing to from `now`: at least one step
/// of what the song keeps (a hundredth of the pair, four of a hundred). // r48:kits
pub(super) fn step_swing(groove: Option<cantus_core::ClipGroove>, amount: f32) -> f32 {
    let now = swing_of(groove);
    let pool = groove.is_some_and(|g| matches!(g.source, GrooveSource::Pool { .. }));
    if pool || amount == now || (amount - now).abs() >= SWING_STEP {
        return amount;
    }
    let on = (now / SWING_STEP).round() * SWING_STEP;
    (on + SWING_STEP.copysign(amount - now)).clamp(0.0, 100.0)
}

/// How much of a hundred a step of a built-in swing is.
const SWING_STEP: f32 = 4.0;

/// A groove for every note clip of the pattern, a knob's drag one step.
fn set_swing(app: &mut CantusApp, track: TrackId, clip: ClipId, amount: f32) {
    let p = app.project();
    let now = p
        .track(track)
        .and_then(|t| t.clip(clip))
        .and_then(|c| c.groove);
    let grid = if app.rack.grid >= cantus_core::Ticks::EIGHTH {
        SwingGrid::Eighths
    } else {
        SwingGrid::Sixteenths
    };
    let groove = with_swing(now, amount, grid);
    if groove == now {
        return;
    }
    let clips = match cantus_core::pattern::PatternRegion::of(p, track, clip) {
        Some(region) => region.clips,
        None => vec![(track, clip)],
    };
    let commands: Vec<Command> = clips
        .iter()
        .filter(|(t, c)| {
            p.track(*t)
                .and_then(|x| x.clip(*c))
                .is_some_and(|c| c.audio.is_none() && c.automation.is_none())
        })
        .map(|(t, c)| Command::SetClipGroove {
            track: *t,
            clip: *c,
            groove,
        })
        .collect();
    let batch = Command::Batch {
        label_key: "cmd.notefx.groove".into(),
        commands,
    };
    app.exec_merging(batch, MergeKey::of(&("rack-swing", clip.0)));
}

/// The head, at the top of `ui`.
pub(super) fn show(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    track: TrackId,
    clip: ClipId,
    pattern: Pattern,
) {
    let s = Style::current();
    let id = ui.id().with("rack-head");
    let groove = app
        .project()
        .track(track)
        .and_then(|t| t.clip(clip))
        .and_then(|c| c.groove);
    let name = app
        .project()
        .track(track)
        .and_then(|t| t.clip(clip))
        .map_or(String::new(), |c| c.name.clone());
    let grid_key = GRIDS
        .iter()
        .find(|(_, g)| *g == app.rack.grid.0)
        .map_or("grid.sixteenth", |(k, _)| *k);
    // A built-in swing is the swing's knob; a groove of the song's is named.
    let groove_name = match groove.map(|g| g.source) {
        Some(g @ GrooveSource::Pool { .. }) => crate::notefx_ui::groove_name(app.project(), &g),
        _ => t("notefx.groove.none"),
    };
    let swing = swing_of(groove);
    let values: [String; 6] = [
        name,
        t(grid_key),
        app.rack.velocity.to_string(),
        groove_name,
        format!("{swing:.0} %"),
        pattern.count.to_string(),
    ];
    let labels = LABELS.map(t);

    // The line each unit is on and where it begins.
    let full = ui.available_width();
    let left = ui.available_rect_before_wrap().left();
    let right = left + full - s.s(EDGE);
    let mut widths = [0.0f32; 6];
    for i in 0..6 {
        let w = unit_width(ui.ctx(), &labels[i], &values[i], false, &s);
        widths[i] = w + if i == SWING { s.s(KNOB + GAP) } else { 0.0 };
    }
    let per_bar = (app.project().time_signature.ticks_per_bar().0 / pattern.step.0.max(1)).max(1);
    let bars = pattern
        .count
        .div_ceil(per_bar as usize)
        .clamp(1, super::MAP_BARS);
    let map_w = if bars > 1 {
        s.s(super::MAP_CELL) * bars as f32 + s.s(UNITS)
    } else {
        0.0
    };
    let fit_w = if app.rack.fit { 0.0 } else { s.s(24.0) };
    // The step count stands over the last step it counts.
    let end = app.rack.geometry.as_ref().map_or(right, |g| {
        let caps = g.step_w * 0.115;
        g.grid_left + (g.steps as f32 - g.scroll_steps) * g.step_w - 1.5 * caps.min(3.0)
    });
    let end = end.min(right);
    let cluster = widths[STEPS] + map_w + fit_w;
    let mut places = [(0usize, 0.0f32); 6];
    let (mut line, mut x) = (0, left + s.s(EDGE));
    for i in 0..STEPS {
        if x + widths[i] > right && x > left + s.s(EDGE) + 1.0 {
            line += 1;
            x = left + s.s(EDGE);
        }
        places[i] = (line, x);
        x += widths[i] + s.s(UNITS);
    }
    let end = if x + cluster <= end {
        end
    } else {
        if x + cluster > right {
            line += 1;
        }
        right
    };
    places[STEPS] = (line, end - widths[STEPS]);
    // The rows begin under its edge: the window's own space after a widget is not added.
    ui.spacing_mut().item_spacing.y = 0.0;
    let height = s.s(H + LINE * line as f32);
    let (rect, _) = ui.allocate_exact_size(vec2(full, height), Sense::hover());
    let rects: [Rect; 6] = std::array::from_fn(|i| {
        let (line, x) = places[i];
        let cy = rect.top() + s.s(H * 0.5 + LINE * line as f32);
        Rect::from_min_size(
            pos2(x, cy - s.s(10.0)),
            vec2(widths[i].min(right - x), s.s(20.0)),
        )
    });

    kit::with_brush(ui.painter(), |b| {
        b.register(rect, "view_toolbar", &[Tok::Panel, Tok::Text], &[]);
        b.rect(
            b.snap_rect(rect),
            Fill::Solid(kit::color::opaque(s.t.panel)),
        );
    });
    // The head's own menu, on its ground: fit the pattern to the width.
    let ground = ui.interact(rect, id, Sense::click());
    egui::Popup::context_menu(&ground)
        .frame(egui::Frame::NONE)
        .show_fit(|ui| {
            let items = [Item::action(Src::Key("rack.fit"))];
            let (_, clicks) = kit::widgets::menu_list(ui, &items, 220.0);
            if clicks.clicked.is_some() {
                app.rack.fit = true;
                ui.close();
            }
        });

    let inks = (s.t.text_dim, s.t.text);
    let mut responses = Vec::with_capacity(6);
    for (i, r) in rects.iter().enumerate() {
        let sense = match i {
            GRID | GROOVE => Sense::click(),
            VELOCITY => Sense::click_and_drag(),
            _ => Sense::hover(),
        };
        let hot = r.expand2(vec2(s.s(4.0), 0.0));
        // Under the pointer the arrow takes its own room, past the value.
        let hot = if matches!(i, GRID | GROOVE) {
            Rect::from_min_max(hot.min, hot.max + vec2(s.s(ARROW), 0.0))
        } else {
            hot
        };
        responses.push(ui.interact(hot, id.with(i), sense));
    }
    kit::with_brush(ui.painter(), |b| {
        for (i, r) in rects.iter().enumerate() {
            let menu = matches!(i, GRID | GROOVE);
            let hovered = responses[i].hovered() && (menu || i == VELOCITY);
            let pair = (labels[i].as_str(), values[i].as_str());
            if i == SWING {
                // Its knob stands between the two.
                let a = label_text(pair.0, inks.0);
                let _ = text::paint(b, *r, &a, s.tk());
                let v = value_text(pair.1, inks.1);
                let w = text::measure(b.ctx(), &v, s.tk()).x;
                let at = Rect::from_min_max(pos2(r.right() - w - 1.0, r.top()), r.max);
                let _ = text::paint(b, at, &v, s.tk());
                continue;
            }
            let room = if menu { s.s(ARROW) } else { 0.0 };
            let r = Rect::from_min_max(r.min, r.max + vec2(room, 0.0));
            unit(b, r, pair, hovered, menu, inks, &s);
        }
    });

    let tip = |words: &str, context: &str, caps: Caps| {
        hint::set_text(ui.ctx(), words, context, caps);
    };
    let list = Caps {
        menu: true,
        ..Caps::NONE
    };
    if responses[PATTERN].hovered() {
        let (from, _, _) = crate::views::bars::bbt(app.project(), pattern.start);
        let last = pattern.start + pattern.window() - cantus_core::Ticks(1);
        let (to, _, _) = crate::views::bars::bbt(app.project(), last);
        let bars = tf("rack.bars", &[("from", &from), ("to", &to)]);
        tip(&values[PATTERN], &bars, Caps::NONE);
    }
    if responses[STEPS].hovered() {
        let n = app.project().tracks.len();
        let words = tf("rack.counts", &[("pads", &n), ("steps", &pattern.count)]);
        tip(&words, "", Caps::NONE);
    }
    if responses[GRID].hovered() {
        tip(&t("rack.grid_tip"), "", list);
    }
    if responses[GROOVE].hovered() {
        tip(&t("notefx.groove.rack_tip"), "", list);
    }
    // The bare head: what its right-click does.
    if ground.hovered() {
        tip(&t("rack.fit_tip"), "", list);
    }
    egui::Popup::menu(&responses[GRID])
        .frame(egui::Frame::NONE)
        .show_fit(|ui| {
            if let Some(g) = crate::views::arrangement::grid_menu(ui, app.rack.grid) {
                app.rack.grid = g;
                app.rack.scroll_steps = 0.0;
                app.rack.fit = true;
                ui.close();
            }
        });
    if responses[GROOVE].clicked() {
        app.notefx.groove_pattern = true;
        app.notefx.groove_menu = Some((track, clip, rects[GROOVE]));
    }
    velocity(app, ui, &responses[VELOCITY]);

    // The swing's knob, in its gap.
    let label_w = unit_width(ui.ctx(), &labels[SWING], "", false, &s) - s.s(GAP);
    let knob = Rect::from_center_size(
        pos2(
            rects[SWING].left() + label_w + s.s(GAP + KNOB * 0.5),
            rects[SWING].center().y,
        ),
        vec2(s.s(calm::KNOB), s.s(calm::KNOB)),
    );
    let mut amount = swing;
    let name = chrome::word("rack_look.swing");
    let resp = row_knob(
        ui,
        knob,
        "rack-swing",
        &mut amount,
        0.0..=100.0,
        0.0,
        name,
        Unit::Percent,
    );
    if resp.changed() {
        // r48:kits — a drag's small moves add up in the knob; a key's press is a step.
        let to = match resp.dragged() {
            true => amount,
            false => step_swing(groove, amount),
        };
        set_swing(app, track, clip, to);
    }
    if resp.drag_stopped() {
        app.end_gesture();
    }

    // Left of the step count: the key that fits the pattern to the width again, and the
    // pattern's map.
    let mut x = rects[STEPS].left();
    let cy = rects[STEPS].center().y;
    if !app.rack.fit {
        let r = Rect::from_center_size(pos2(x - s.s(14.0), cy), vec2(s.s(20.0), s.s(20.0)));
        x -= fit_w;
        let resp = ui.interact(r, id.with("fit"), Sense::click());
        let ink = if resp.hovered() {
            s.t.text
        } else {
            s.t.text_dim
        };
        crate::icons::paint(
            ui.painter(),
            r.shrink(s.s(3.0)),
            crate::icons::Icon::Zoom,
            ink,
        );
        if resp.hovered() {
            hint::set_text(ui.ctx(), &t("rack.fit"), "", Caps::NONE);
        }
        if resp.clicked() {
            app.rack.fit = true;
        }
    }
    app.rack.map = None;
    if bars > 1 {
        let w = s.s(super::MAP_CELL) * bars as f32;
        let r = Rect::from_min_size(pos2(x - s.s(UNITS) - w, cy - s.s(10.0)), vec2(w, s.s(20.0)));
        if r.left() > rect.left() {
            super::map_in(app, ui, r, bars, per_bar, &pattern, &s);
        }
    }
}

/// The velocity a step drawn by hand gets: dragged up and down, the wheel a step at a
/// time, a double click back to a hundred.
fn velocity(app: &mut CantusApp, ui: &mut egui::Ui, resp: &egui::Response) {
    if resp.hovered() || resp.dragged() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeVertical);
        hint::set_text(
            ui.ctx(),
            chrome::word("rack_look.velocity.tip"),
            "",
            Caps::NONE,
        );
    }
    let now = f32::from(app.rack.velocity);
    if resp.drag_started() {
        app.rack.velocity_at = now;
    }
    if resp.dragged() {
        app.rack.velocity_at -= resp.drag_delta().y * 0.5;
        app.rack.velocity_at = app.rack.velocity_at.clamp(1.0, 127.0);
        app.rack.velocity = app.rack.velocity_at.round() as u8;
    } else if resp.hovered() {
        // r48:kits — by the notches themselves, not the frames their motion is smoothed
        // over; a touchpad's small moves add up to one.
        let notches = super::chrome::notches(ui);
        if notches != 0.0 {
            let on = app.rack.velocity_at;
            let from = if (on - now).abs() < 1.0 { on } else { now };
            let to = (from + notches).clamp(1.0, 127.0);
            app.rack.velocity_at = to;
            app.rack.velocity = if to >= now { to.floor() } else { to.ceil() } as u8;
        }
    }
    if resp.double_clicked() {
        app.rack.velocity = 100;
    }
}

/// The edge between the head and the rows, and the playing step's mark on it.
pub(super) fn foot(b: &mut Brush, sc: &Scene<'_>, full: Rect, y: f32, grid: Rect, s: &Style) {
    let edge = b.snap(y) - b.px();
    b.rect(
        Rect::from_min_max(pos2(full.left(), edge), pos2(full.right(), edge + b.px())),
        Fill::Solid(sc.d.rack_divider),
    );
    if let Some(step) = sc.mark.filter(|_| !sc.geo.rows.is_empty()) {
        let c = sc.cap(0, step);
        if c.left() >= grid.left() - 1.0 && c.right() <= grid.right() + 1.0 {
            calm::tick(b, sc, step, edge, s);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cantus_core::{ClipGroove, GrooveId};

    /// The knob's number is a built-in swing's amount over its range (50 to 75 % of the
    /// pair), nought is no groove at all, and a groove of the song's keeps its name: its
    /// timing is what the knob sets.
    #[test]
    fn the_swing_knob_and_the_pattern_s_groove_say_the_same() {
        assert_eq!(swing_of(None), 0.0);
        let at = |x| with_swing(None, x, SwingGrid::Sixteenths);
        assert_eq!(at(0.0), None);
        assert_eq!(at(1.0), None, "less than a step of the swing's");
        let g = at(12.0).expect("a swing");
        let percent = 53;
        let grid = SwingGrid::Sixteenths;
        assert_eq!(g.source, GrooveSource::Swing { grid, percent });
        assert_eq!(swing_of(Some(g)), 12.0);
        assert_eq!(swing_of(at(100.0)), 100.0);
        assert_eq!(with_swing(Some(g), 0.0, grid), None);
        // The grid it already swings stays.
        let eighths = with_swing(None, 40.0, SwingGrid::Eighths);
        let more = with_swing(eighths, 80.0, grid).expect("a swing");
        let grid = SwingGrid::Eighths;
        assert_eq!(more.source, GrooveSource::Swing { grid, percent: 70 });
        // A groove of the song's.
        let pool = ClipGroove::new(GrooveSource::Pool { id: GrooveId(7) });
        assert_eq!(swing_of(Some(pool)), 100.0);
        let half = with_swing(Some(pool), 50.0, grid).expect("still it");
        assert_eq!((half.source, half.timing), (pool.source, 0.5));
    }
}
