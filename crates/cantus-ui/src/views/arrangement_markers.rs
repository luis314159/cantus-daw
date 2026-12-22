//! The markers on the ruler (round 29, ADR 0060): FL's playlist markers and Cubase's
//! marker track. A lane under the loop lane, there while the song has markers: each marker
//! a tab with its name in its colour (the track palette's, or the accent) and a line down
//! from it. Click a marker to put the playhead there (anywhere on its tab, as in FL —
//! review 2); double-click it to rename it; drag it along the grid; its menu renames,
//! recolours, loops, selects or exports to the next marker, and removes it. Markers on one
//! tick sit side by side. Double-click the lane to
//! add a marker there (Alt+M adds one at the playhead); the lane's menu adds a marker or a
//! metre change, jumps to a marker by name, loops and selects between markers, and shows
//! or hides the tempo track.

use super::{beats_to_ticks, chrome, ticks_to_beats, TimelineGeometry};
use crate::app::CantusApp;
use crate::i18n::t;
use crate::kit::color::with_alpha;
use crate::kit::hint::{self, Caps};
use crate::kit::menu::{Check, Item};
use crate::kit::popup_fit::PopupFit as _; // r51:window — issue #6
use crate::kit::text::{self, Role, Src, Text};
use crate::kit::{self, Brush, Fill, Style, Tok};
use cantus_core::tempo::{Marker, MarkerId};
use cantus_core::{Color, Command, MergeKey, Ticks};
use egui::{pos2, vec2, Align2, Color32, Id, Rect, Sense};

/// The marker lane's height at full size.
pub const MARKER_H: f32 = 18.0; // r37:finish (was 16: the names a size up)

/// What the marker lane remembers between frames.
#[derive(Clone, Debug, Default)]
pub struct State {
    /// The marker being renamed, and the words so far.
    rename: Option<(MarkerId, String)>,
    /// What the lane's menu was opened on.
    menu: Option<MenuOn>,
    /// The marker whose colours are offered, and the pass they were offered in (the click
    /// that offered them is not a click away from them).
    colour: Option<(MarkerId, u64)>,
    /// Each visible marker's tab and its name's letters, last frame (published geometry:
    /// tests aim with it).
    drawn: Vec<(MarkerId, Rect, Rect)>,
    /// The marker being dragged and the pointer's distance from its tick at the press.
    grab: Option<(MarkerId, Ticks)>,
}

impl State {
    /// Each visible marker's tab and its letters as drawn last frame.
    pub fn tabs(&self) -> &[(MarkerId, Rect, Rect)] {
        &self.drawn
    }

    /// The marker being renamed.
    pub fn renaming(&self) -> Option<MarkerId> {
        self.rename.as_ref().map(|(id, _)| *id)
    }

    /// The marker whose colours are offered.
    pub fn colours_open(&self) -> Option<MarkerId> {
        self.colour.map(|(id, _)| id)
    }
}

/// Offer `id`'s colours (the menu's *Colour…*), from this pass on.
pub fn offer_colours(app: &mut CantusApp, id: MarkerId, ctx: &egui::Context) {
    app.arrangement.markers.colour = Some((id, ctx.cumulative_pass_nr()));
}

#[derive(Copy, Clone, Debug, PartialEq)]
enum MenuOn {
    Marker(MarkerId),
    At(Ticks),
}

/// The lane's height: r39:el-arrange — the sections and markers lane, under the ruler's
/// numbers, there unless the corner's lanes menu hides it.
pub(super) fn height(app: &CantusApp, s: &Style) -> f32 {
    if app.arrangement.show_sections {
        s.s(super::ruler::SECTIONS_H)
    } else {
        0.0
    }
}

/// A marker's colour on screen.
fn ink(m: &Marker, s: &Style) -> Color32 {
    m.color.map_or(s.t.highlight, crate::theme::track_color)
}

/// Where each visible marker's tab is, and where its name's letters are.
fn tabs(
    app: &CantusApp,
    ctx: &egui::Context,
    geo: &TimelineGeometry,
    lane: Rect,
    s: &Style,
) -> Vec<(MarkerId, Rect, Rect)> {
    let k = s.k;
    let markers = &app.project().markers;
    let mut out: Vec<(MarkerId, Rect, Rect)> = Vec::with_capacity(markers.len());
    let mut i = 0;
    // Where the last tab drawn ended: a run too close behind a narrow one starts after it,
    // its line still at its tick (review 3: no tab under another, each one clickable).
    let mut floor = f32::NEG_INFINITY;
    while i < markers.len() {
        // A run of markers on one tick shares the room before the next marker on another
        // tick, side by side, each name elided to its share (reviews 2 and 3: a run's tabs
        // ran over the next marker, or the last of it was left 6 px wide under it).
        let tick = markers[i].tick;
        let run = markers[i..].iter().take_while(|m| m.tick == tick).count();
        let at = geo.x(ticks_to_beats(tick));
        let next = markers
            .get(i + run)
            .map_or(f32::INFINITY, |n| geo.x(ticks_to_beats(n.tick)));
        if at > lane.right() || next < lane.left() {
            i += run;
            continue;
        }
        let at = at.max(floor);
        let room = (next - 2.0 * k - at).max(6.0 * k * run as f32);
        let mut x = at;
        // Whole names while the whole run fits (review 4: every tab but the last was cut to
        // an equal share even then), else an equal share each.
        let widths: Vec<f32> = markers[i..i + run]
            .iter()
            .map(|m| {
                text::measure(
                    ctx,
                    &Text::new(&m.name, Role::Label, s.t.text).caps(false),
                    s.tk(),
                )
                .x
            })
            .collect();
        let needs: f32 = widths.iter().map(|w| w + 10.0 * k).sum::<f32>() + k * (run as f32 - 1.0);
        let all_fit = needs <= room;
        for (n, (m, &w)) in markers[i..i + run].iter().zip(&widths).enumerate() {
            let share_end = at + room * (n + 1) as f32 / run as f32;
            let want = x + w + 10.0 * k;
            let right = if all_fit {
                want
            } else {
                want.min(share_end).max(x + 6.0 * k)
            };
            let tab =
                Rect::from_min_max(pos2(x, lane.top() + 1.0), pos2(right, lane.bottom() - 1.0));
            let letters = Rect::from_min_max(
                pos2(x + 4.0 * k, tab.top()),
                pos2((x + 4.0 * k + w).min(tab.right() - 2.0 * k), tab.bottom()),
            );
            out.push((m.id, tab, letters));
            x = right + 1.0 * k;
            floor = x;
        }
        i += run;
    }
    out
}

/// The markers over the sections lane (r39:el-arrange; `des-arrange`, *Marker*): a 1-px
/// ink 2 line, a 6 × 7 pennant and the name in 10 ink 2; below 20 px a bar, the pennant
/// only. The lane's ground and the sections under them are `arrangement_sections`'.
pub(super) fn paint(b: &mut Brush, app: &CantusApp, geo: &TimelineGeometry, lane: Rect, s: &Style) {
    if lane.height() <= 0.0 {
        return;
    }
    let ink = super::slate::Ink::of(s);
    let k = s.k;
    b.register(lane, "marker_lane", &[Tok::Ink, Tok::Highlight], &[]);
    let ts = app.project().time_signature;
    let bar_px = ts.numerator as f32 * 4.0 / ts.denominator as f32 * geo.px_per_beat;
    let renaming = app.arrangement.markers.rename.as_ref().map(|(id, _)| *id);
    for (id, tab, _) in tabs(app, b.ctx(), geo, lane, s) {
        let Some(m) = app.project().marker(id) else {
            continue;
        };
        let c = m.color.map_or(ink.ink2, crate::theme::track_color);
        let at = geo.x(ticks_to_beats(m.tick));
        b.vline(at, lane.top() + 3.0 * k, lane.bottom(), b.px(), c);
        let top = lane.top() + 4.0 * k;
        b.polygon(
            &[
                pos2(at, top),
                pos2(at + 6.0 * k, top + 2.0 * k),
                pos2(at, top + 7.0 * k),
            ],
            c,
        );
        if renaming == Some(id) || bar_px < 20.0 * k {
            continue;
        }
        let _ = super::slate::say(
            b,
            Rect::from_min_max(pos2(at + 8.0 * k, tab.top()), tab.max),
            &m.name,
            super::slate::W::Regular,
            10.0,
            ink.ink2,
            Align2::LEFT_CENTER,
            s,
        );
    }
}

/// The markers' lines down the lanes, faint, so a section reads under its name.
pub(super) fn paint_lines(
    b: &mut Brush,
    app: &CantusApp,
    geo: &TimelineGeometry,
    lanes: Rect,
    s: &Style,
) {
    for m in &app.project().markers {
        let x = geo.x(ticks_to_beats(m.tick));
        if x >= lanes.left() && x <= lanes.right() {
            b.vline(
                x,
                lanes.top(),
                lanes.bottom(),
                b.px(),
                with_alpha(ink(m, s), 0.45),
            );
        }
    }
}

/// The tick under `x`, on the grid unless `free` or snap is off.
fn tick_at(app: &CantusApp, geo: &TimelineGeometry, x: f32, free: bool) -> Ticks {
    let t = beats_to_ticks(geo.beats(x).max(0.0));
    if free || !app.arrangement.snap {
        t
    } else {
        crate::views::bars::snap(app.project(), t, app.arrangement.grid)
    }
}

/// The lane's gestures and each marker's (registered after the timeline's response). The
/// lane's own response first, the markers' over it.
pub(super) fn input(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    geo: &TimelineGeometry,
    lane: Rect,
    s: &Style,
) {
    // A drag released with its tab out of view is never told it stopped: it ends here,
    // its grab and its undo step with it (review 5).
    if app.arrangement.markers.grab.is_some() && !ui.input(|i| i.pointer.primary_down()) {
        app.arrangement.markers.grab = None;
        app.end_gesture();
    }
    if lane.height() <= 0.0 {
        return;
    }
    let mods = ui.input(|i| i.modifiers);
    let resp = ui.interact(lane, Id::new("arrangement-marker-lane"), Sense::click());
    if resp.hovered() {
        hint::set_text(
            ui.ctx(),
            &t("tempo.marker_lane"),
            "",
            Caps {
                menu: true,
                ..Caps::NONE
            },
        );
    }
    if resp.double_clicked() {
        if let Some(p) = resp.interact_pointer_pos() {
            let at = tick_at(app, geo, p.x, mods.command);
            if let Some(id) = app.add_marker(at) {
                let name = app.project().marker(id).map(|m| m.name.clone());
                app.arrangement.markers.rename = name.map(|n| (id, n));
            }
        }
    }
    if resp.secondary_clicked() {
        if let Some(p) = resp.interact_pointer_pos() {
            app.arrangement.markers.menu = Some(MenuOn::At(tick_at(app, geo, p.x, mods.command)));
        }
    }
    egui::Popup::context_menu(&resp)
        .frame(chrome::menu_frame())
        .show_fit(|ui| lane_menu(app, ui));

    // r39:el-arrange — the sections over the lane's own response, under the markers' tabs.
    super::ruler::sections::input(app, ui, geo, lane, s);
    let drawn = tabs(app, ui.ctx(), geo, lane, s);
    app.arrangement.markers.drawn.clone_from(&drawn);
    for (id, tab, _letters) in drawn {
        let r = ui.interact(tab, Id::new(("marker", id.0)), Sense::click_and_drag());
        if r.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            let name = app
                .project()
                .marker(id)
                .map(|m| m.name.clone())
                .unwrap_or_default();
            hint::set_text(
                ui.ctx(),
                &t("tempo.marker"),
                &name,
                Caps {
                    menu: true,
                    ..Caps::NONE
                },
            );
        }
        // A click goes there; a double-click (the click went there first) renames.
        if r.double_clicked() {
            if let Some(m) = app.project().marker(id).cloned() {
                app.arrangement.markers.rename = Some((id, m.name));
            }
        } else if r.clicked() {
            if let Some(m) = app.project().marker(id).cloned() {
                app.seek(m.tick);
            }
        }
        if r.dragged_by(egui::PointerButton::Primary) {
            if let (Some(p), Some(m)) =
                (r.interact_pointer_pos(), app.project().marker(id).cloned())
            {
                // By the pointer's travel from the press, snapped: grabbing a tab away
                // from its line never jumps it (review 3).
                let raw = |x: f32| beats_to_ticks(geo.beats(x).max(0.0));
                if app.arrangement.markers.grab.is_none_or(|g| g.0 != id) {
                    let press = ui.input(|i| i.pointer.press_origin()).map_or(p.x, |o| o.x);
                    app.arrangement.markers.grab = Some((id, raw(press) - m.tick));
                }
                let grab = app.arrangement.markers.grab.map_or(Ticks::ZERO, |g| g.1);
                let free = (raw(p.x) - grab).max(Ticks::ZERO);
                let at = if mods.command || !app.arrangement.snap {
                    free
                } else {
                    crate::views::bars::snap(app.project(), free, app.arrangement.grid)
                };
                if at != m.tick {
                    app.exec_merging(
                        Command::SetMarker {
                            marker: Marker { tick: at, ..m },
                        },
                        MergeKey::of(&("marker-move", id.0)),
                    );
                }
            }
        }
        if r.drag_stopped() {
            app.arrangement.markers.grab = None;
            app.end_gesture();
        }
        if r.secondary_clicked() {
            app.arrangement.markers.menu = Some(MenuOn::Marker(id));
        }
        egui::Popup::context_menu(&r)
            .frame(chrome::menu_frame())
            .show_fit(|ui| marker_menu(app, ui, id));
        if app.arrangement.markers.colours_open() == Some(id) {
            colours(app, ui, id, tab, s);
        }
    }
    rename(app, ui, geo, lane, s);
}

/// A marker's menu.
fn marker_menu(app: &mut CantusApp, ui: &mut egui::Ui, id: MarkerId) {
    let Some(m) = app.project().marker(id).cloned() else {
        return;
    };
    let next = app
        .project()
        .markers
        .iter()
        .find(|n| n.tick > m.tick)
        .map(|n| n.id);
    let to_next = |label: &'static str| Item::Action {
        label: Src::Key(label),
        check: Check::None,
        shortcut: None,
        submenu: false,
        enabled: next.is_some(),
    };
    let items = [
        Item::action(Src::Key("tempo.menu.rename_marker")),
        Item::action(Src::Key("tempo.menu.colour")),
        Item::Separator,
        to_next("tempo.menu.loop_next"),
        to_next("tempo.menu.select_next"),
        to_next("tempo.menu.export_next"),
        Item::Separator,
        Item::action(Src::Key("tempo.menu.remove_marker")),
    ];
    match kit::widgets::menu_list(ui, &items, 240.0).1.clicked {
        Some(0) => {
            app.arrangement.markers.rename = Some((id, m.name));
            ui.close();
        }
        Some(1) => {
            offer_colours(app, id, ui.ctx());
            ui.close();
        }
        Some(3) => {
            if let Some((a, b)) = next.and_then(|n| app.span_between(id, n)) {
                app.loop_span(a, b);
            }
            ui.close();
        }
        Some(4) => {
            if let Some((a, b)) = next.and_then(|n| app.span_between(id, n)) {
                app.set_time_selection(a, b);
            }
            ui.close();
        }
        Some(5) => {
            if let Some(n) = next {
                app.export_between_markers(id, n);
            }
            ui.close();
        }
        Some(7) => {
            app.exec(Command::RemoveMarker { id });
            ui.close();
        }
        Some(_) => ui.close(),
        None => {}
    }
}

/// The lane's menu: a marker or a metre change added where it was opened, a jump to any
/// marker by name, looping and selecting between markers, the tempo track shown.
fn lane_menu(app: &mut CantusApp, ui: &mut egui::Ui) {
    let at = match app.arrangement.markers.menu {
        Some(MenuOn::At(t)) => t,
        _ => app.engine.position(),
    };
    let names: Vec<(MarkerId, String)> = app
        .project()
        .markers
        .iter()
        .map(|m| (m.id, m.name.clone()))
        .collect();
    let shown = app.tempo_lane_shown();
    let mut items = vec![
        Item::action(Src::Key("tempo.menu.add_marker")),
        Item::action(Src::Key("tempo.menu.add_metre")),
        Item::Separator,
        Item::action(Src::Key("tempo.menu.loop_markers")),
        Item::action(Src::Key("tempo.menu.select_markers")),
        Item::Action {
            label: Src::Key("tempo.view_menu"),
            check: if shown { Check::On } else { Check::Off },
            shortcut: None,
            submenu: false,
            enabled: true,
        },
        // r39:el-arrange — a section of the selection, or of four bars here (ADR 0113).
        Item::action(Src::Key("arrange.lanes.add_section")),
    ];
    let first_name = items.len() + 2;
    if !names.is_empty() {
        items.push(Item::Separator);
        items.push(Item::Band(Src::Key("tempo.menu.go_to")));
        for (_, n) in &names {
            items.push(Item::action(Src::Str(n)));
        }
    }
    match kit::widgets::menu_list(ui, &items, 240.0).1.clicked {
        Some(0) => {
            if let Some(id) = app.add_marker(at) {
                let name = app.project().marker(id).map(|m| m.name.clone());
                app.arrangement.markers.rename = name.map(|n| (id, n));
            }
            ui.close();
        }
        Some(6) => {
            let _ = super::ruler::sections::add_here(app, at);
            ui.close();
        }
        Some(1) => {
            super::tempo::add_metre_change(app, at);
            ui.close();
        }
        Some(3) => {
            app.loop_between_markers(at);
            ui.close();
        }
        Some(4) => {
            app.select_between_markers(at);
            ui.close();
        }
        Some(5) => {
            app.toggle_tempo_lane();
            ui.close();
        }
        Some(i) if i >= first_name && i - first_name < names.len() => {
            let id = names[i - first_name].0;
            if let Some(m) = app.project().marker(id) {
                let tick = m.tick;
                app.seek(tick);
            }
            ui.close();
        }
        Some(_) => ui.close(),
        None => {}
    }
}

/// A marker's name being typed: the kit's field over its tab; Enter or a click away keeps
/// it, Esc leaves the name as it was.
fn rename(app: &mut CantusApp, ui: &mut egui::Ui, geo: &TimelineGeometry, lane: Rect, s: &Style) {
    let Some((id, mut words)) = app.arrangement.markers.rename.take() else {
        return;
    };
    let Some(m) = app.project().marker(id) else {
        return;
    };
    let k = s.k;
    // On its own tab (review 3: a marker beside another on one tick was renamed over it).
    let x = app
        .arrangement
        .markers
        .drawn
        .iter()
        .find(|d| d.0 == id)
        .map_or_else(|| geo.x(ticks_to_beats(m.tick)), |d| d.1.left());
    let fid = Id::new(("marker-rename", id.0));
    let mut event = None;
    egui::Area::new(fid.with("area"))
        .order(egui::Order::Foreground)
        .fixed_pos(pos2(x + 2.0 * k, lane.top()))
        .show(ui.ctx(), |ui| {
            let (line, _) = ui
                .allocate_exact_size(vec2(140.0 * k, lane.height().max(18.0 * k)), Sense::hover());
            let out = crate::kit::field::Field::new(fid)
                .scale(k)
                .opens_when_shown()
                .show(ui, line, &mut words);
            event = out.event;
        });
    match event {
        Some(crate::kit::field::Event::Commit) => app.rename_marker(id, &words),
        Some(crate::kit::field::Event::Cancel) => {}
        None => app.arrangement.markers.rename = Some((id, words)),
    }
}

/// The track palette offered for a marker (and the accent), as swatches under its tab.
fn colours(app: &mut CantusApp, ui: &mut egui::Ui, id: MarkerId, tab: Rect, s: &Style) {
    let k = s.k;
    let side = 16.0 * k;
    let choices: Vec<Option<Color>> = std::iter::once(None)
        .chain(Color::PALETTE.iter().copied().map(Some))
        .collect();
    let mut picked = None;
    let mut away = false;
    let area = egui::Area::new(Id::new(("marker-colours", id.0)))
        .order(egui::Order::Foreground)
        .fixed_pos(pos2(tab.left(), tab.bottom() + 2.0 * k))
        .show(ui.ctx(), |ui| {
            let w = side * choices.len() as f32 + 4.0 * k * (choices.len() + 1) as f32;
            let (rect, _) = ui.allocate_exact_size(vec2(w, side + 8.0 * k), Sense::hover());
            let mut rects = Vec::with_capacity(choices.len());
            for (i, _) in choices.iter().enumerate() {
                let x = rect.left() + 4.0 * k + i as f32 * (side + 4.0 * k);
                let r = Rect::from_min_size(pos2(x, rect.top() + 4.0 * k), vec2(side, side));
                if ui
                    .interact(r, Id::new(("marker-colour", id.0, i)), Sense::click())
                    .clicked()
                {
                    picked = Some(i);
                }
                rects.push(r);
            }
            let current = app.project().marker(id).and_then(|m| m.color);
            kit::with_brush(ui.painter(), |b| {
                b.rrect(rect, 4.0 * k, Fill::Solid(s.t.panel));
                for (r, c) in rects.iter().zip(&choices) {
                    let fill = c.map_or(s.t.highlight, crate::theme::track_color);
                    b.rrect(*r, 3.0 * k, Fill::Solid(fill));
                    if *c == current {
                        b.rrect_stroke(r.expand(1.5 * k), 4.0 * k, 1.5 * k, s.t.text);
                    }
                }
            });
        });
    // A click away closes them — not the click that offered them, in this same pass
    // (review 2) — and so does Esc.
    let offered = app.arrangement.markers.colour.map_or(0, |(_, pass)| pass);
    if area.response.clicked_elsewhere() && ui.ctx().cumulative_pass_nr() > offered {
        away = true;
    }
    if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        away = true;
    }
    if let Some(i) = picked {
        if let Some(m) = app.project().marker(id).cloned() {
            app.exec(Command::SetMarker {
                marker: Marker {
                    color: choices[i],
                    ..m
                },
            });
        }
        app.arrangement.markers.colour = None;
    } else if away {
        app.arrangement.markers.colour = None;
    }
}

/// Start renaming marker `id` (one just added), its name so far `name`.
pub(super) fn rename_now(app: &mut CantusApp, id: MarkerId, name: Option<String>) {
    app.arrangement.markers.rename = name.map(|n| (id, n));
}
