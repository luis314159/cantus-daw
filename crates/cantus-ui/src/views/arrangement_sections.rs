//! r39:el-arrange — the sections lane (ADR 0113; `des-arrange`, *Sections lane*): the song's
//! named spans above the tracks, each with its length ("Drop · 8 bars"), the playing one in
//! ink 1, every other one a step lighter; the markers over them. A section under the
//! pointer lifts and shows its end grip; a click selects it, a double-click renames it,
//! its end's drag resizes it; its menu renames, recolours, selects or loops its time, fits it
//! to the time selection and removes it. The lane's menu makes a section of the time
//! selection, or of the four bars under the pointer.
//!
//! r40:ripple — **a drag moves its bars on every track** (ADR 0116 §3, des-arrange: "Ctrl
//! copies, Shift inserts"; Alt leaves the bar lines): while it is dragged nothing changes —
//! the section rides as a ghost, the bars it would replace or the line it would go in at are
//! drawn through every lane ([`overlay`]) and the help line says what the drop will do; the
//! drop is one undo step (`CantusApp::drop_section_bars`).

use super::super::slate::{say, width, Ink, W};
use super::super::{beats_to_ticks, chrome, ticks_to_beats, TimelineGeometry};
use crate::app::CantusApp;
use crate::kit::hint::{self, Caps};
use crate::kit::popup_fit::PopupFit as _; // r51:window — issue #6
use crate::kit::{Brush, Fill, Style};
use cantus_core::arrange::{ArrangeCommand, Section, SectionId};
use cantus_core::{Command, MergeKey, Ticks};
use egui::{pos2, Align2, Id, Rect, Sense};

/// The lane's state between frames.
#[derive(Debug, Default)]
pub struct State {
    pub selected: Option<SectionId>,
    /// The section being renamed, and its words so far.
    pub rename: Option<(SectionId, String)>,
    /// A drag: the section, what it was at the press, and whether it moves or resizes.
    grab: Option<(SectionId, Section, bool)>,
    /// Each visible section's span on screen last frame (tests aim with it).
    pub drawn: Vec<(SectionId, Rect)>,
    /// r40:ripple — where a dragged section's bars would land, and how.
    pub landing: Option<crate::ripple_ui::BarsDrop>,
}

/// The sections' spans on screen, in the lane.
fn span(geo: &TimelineGeometry, sec: &Section, lane: Rect) -> Rect {
    Rect::from_min_max(
        pos2(geo.x(ticks_to_beats(sec.start)), lane.top()),
        pos2(geo.x(ticks_to_beats(sec.end())), lane.bottom()),
    )
}

/// How many sections start before `sec` (its rank: every other one is a step lighter).
fn rank(p: &cantus_core::Project, sec: &Section) -> usize {
    p.sections.iter().filter(|o| o.start < sec.start).count()
}

/// The lane: its ground and every section in view.
pub fn paint(b: &mut Brush, app: &CantusApp, geo: &TimelineGeometry, lane: Rect, s: &Style) {
    let ink = Ink::of(s);
    let k = s.k;
    let ground = Ink::to(ink.surface, ink.base, 0.35);
    b.rect(b.snap_rect(lane), Fill::Solid(ground));
    let p = app.project();
    let pos = app.engine.position();
    let st = &app.arrangement.sections;
    let ts = p.time_signature;
    let bar_px = ts.numerator as f32 * 4.0 / ts.denominator as f32 * geo.px_per_beat;
    let pointer = b.ctx().input(|i| i.pointer.hover_pos());
    for (si, sec) in p.sections.iter().enumerate() {
        let r = span(geo, sec, lane);
        if r.right() < lane.left() || r.left() > lane.right() {
            continue;
        }
        let body = r.intersect(lane);
        // r51:desk — a section as a chip tinted in its colour (board «Regla que guía»): its
        // own, or the families' in turn; its start a 2-pt edge in that colour.
        let hue = sec
            .color
            .map(crate::theme::track_color)
            .unwrap_or_else(|| [s.t.hue_tone, s.t.hue_mod, s.t.hue_dynamics][rank(p, sec) % 3]);
        let chip = Rect::from_min_max(
            pos2(r.left() + k, lane.top() + 2.0 * k),
            pos2(r.right() - k, lane.bottom() - k),
        );
        b.rrect(
            b.snap_rect(chip.intersect(lane)),
            s.r(3.0),
            Fill::Solid(Ink::a(crate::kit::color::opaque(hue), 0.22)),
        );
        if r.left() >= lane.left() {
            let e = Rect::from_min_max(chip.left_top(), pos2(chip.left() + 2.0 * k, chip.bottom()));
            b.rect(b.snap_rect(e), Fill::Solid(crate::kit::color::opaque(hue)));
        }
        let selected = st.selected == Some(sec.id);
        let hovered = pointer.is_some_and(|q| body.contains(q));
        if selected {
            b.rrect(
                body.shrink(1.0 * k),
                s.r(3.0),
                Fill::Solid(Ink::a(ink.accent, 0.20)),
            );
            b.rrect_stroke(body.shrink(1.0 * k), s.r(3.0), b.px(), ink.accent);
        } else if hovered {
            b.rrect(
                body.shrink(1.0 * k),
                s.r(3.0),
                Fill::Solid(Ink::a(ink.ink1, 0.08)),
            );
        }
        if hovered || selected {
            let g = Rect::from_min_max(
                pos2(r.right() - 3.0 * k, lane.top() + 4.0 * k),
                pos2(r.right() - 1.0 * k, lane.bottom() - 4.0 * k),
            );
            b.rect(g, Fill::Solid(ink.ink3));
        }
        let playing = sec.contains(pos);
        if st.rename.as_ref().is_some_and(|(id, _)| *id == sec.id) {
            continue;
        }
        // r40:ripple — under a dragged section's ghost, the ghost's name is the one read
        // (text draws over every shape: the ghost cannot hide it).
        let under_ghost = st.landing.as_ref().is_some_and(|d| {
            let (a, b) = (d.dest, d.dest + (d.to - d.from));
            !d.is_still() && sec.start < b && a < sec.end() && sec.id != d.section
        });
        if under_ghost {
            continue;
        }
        // The name keeps to the left edge when the section began before the view.
        let x = r.left().max(lane.left()) + 8.0 * k;
        // r51:desk — every name Medium in the words' ink on its chip; the playing one too.
        let _ = playing;
        let (w, c) = (W::Medium, ink.ink1);
        let room = Rect::from_min_max(
            pos2(x, lane.top()),
            pos2(r.right() - 4.0 * k, lane.bottom()),
        );
        if room.width() < 8.0 * k {
            continue;
        }
        let used = say(b, room, &sec.name, w, 12.0, c, Align2::LEFT_CENTER, s);
        if bar_px >= 20.0 * k {
            let len = app
                .arrangement
                .words
                .sections
                .get(si)
                .map_or("", String::as_str);
            let lx = used.map_or(x, |u| u.rect.right()) + 6.0 * k;
            let need = width(b.ctx(), len, W::Regular, 11.0, s);
            // r51:desk — the board's chips say the name alone; the length only on a chip with
            // room to spare after it (48 pt), so a chip never reads full.
            if lx + need + 48.0 * k <= room.right() {
                let r2 =
                    Rect::from_min_max(pos2(lx, lane.top()), pos2(room.right(), lane.bottom()));
                let _ = say(
                    b,
                    r2,
                    len,
                    W::Regular,
                    11.0,
                    ink.ink2,
                    Align2::LEFT_CENTER,
                    s,
                );
            }
        }
    }
    paint_landing(b, app, geo, lane, s);
}

/// r40:ripple — a dragged section in the lane: the slot its bars leave (dashed, when they
/// move), the ghost where they would land (the selected look, riding), and the line they
/// would go in at (when they insert).
fn paint_landing(b: &mut Brush, app: &CantusApp, geo: &TimelineGeometry, lane: Rect, s: &Style) {
    let Some(d) = app.arrangement.sections.landing.as_ref() else {
        return;
    };
    let ink = Ink::of(s);
    let k = s.k;
    let x = |t: Ticks| geo.x(ticks_to_beats(t));
    let len = d.to - d.from;
    if !d.how.copy {
        let slot = Rect::from_min_max(pos2(x(d.from), lane.top()), pos2(x(d.to), lane.bottom()));
        super::super::paint::dashed_rect(
            b,
            slot.shrink(1.0 * k),
            lane,
            b.px(),
            ink.ink3,
            4.0 * k,
            3.0 * k,
        );
    }
    if d.is_still() {
        return;
    }
    let ghost = Rect::from_min_max(
        pos2(x(d.dest), lane.top()),
        pos2(x(d.dest + len), lane.bottom()),
    );
    let body = ghost.shrink(1.0 * k);
    // Opaque: what it rides over (another section's name) never shows through.
    let ground = Ink::to(ink.surface, ink.base, 0.35);
    b.rrect(
        body,
        s.r(3.0),
        Fill::Solid(Ink::to(ground, ink.accent, 0.30)),
    );
    b.rrect_stroke(body, s.r(3.0), b.px(), ink.accent);
    if let Some(sec) = app.project().section(d.section) {
        let room = Rect::from_min_max(
            pos2(body.left().max(lane.left()) + 6.0 * k, lane.top()),
            pos2(body.right() - 4.0 * k, lane.bottom()),
        );
        if room.width() >= 8.0 * k {
            let _ = say(
                b,
                room,
                &sec.name,
                W::Medium,
                11.0,
                ink.ink1,
                Align2::LEFT_CENTER,
                s,
            );
        }
    }
    if d.how.insert {
        b.vline(x(d.dest), lane.top(), lane.bottom(), 2.0 * k, ink.accent);
    }
}

/// r40:ripple — a dragged section through every lane (des-arrange's *Moving a clip*, for a
/// whole song): the bars it would replace tinted in the accent with accent edges, or — when
/// it inserts — the 2-px accent line it goes in at, with a cap at the top; the slot its bars
/// leave edged in dashes of ink 3.
pub fn overlay(b: &mut Brush, app: &CantusApp, geo: &TimelineGeometry, lanes: Rect, s: &Style) {
    let Some(d) = app.arrangement.sections.landing.as_ref() else {
        return;
    };
    let ink = Ink::of(s);
    let k = s.k;
    let x = |t: Ticks| geo.x(ticks_to_beats(t));
    let len = d.to - d.from;
    if !d.how.copy {
        for t in [d.from, d.to] {
            let xs = x(t);
            if xs >= lanes.left() && xs <= lanes.right() {
                b.dashed(
                    &[pos2(xs, lanes.top()), pos2(xs, lanes.bottom())],
                    b.px(),
                    ink.ink3,
                    4.0 * k,
                    3.0 * k,
                );
            }
        }
    }
    if d.is_still() {
        return;
    }
    if d.how.insert {
        let xi = x(d.dest);
        b.vline(xi, lanes.top(), lanes.bottom(), 2.0 * k, ink.accent);
        let cap = [
            pos2(xi - 5.0 * k, lanes.top()),
            pos2(xi + 5.0 * k, lanes.top()),
            pos2(xi, lanes.top() + 6.0 * k),
        ];
        b.polygon(&cap, ink.accent);
    } else {
        let band = Rect::from_min_max(
            pos2(x(d.dest), lanes.top()),
            pos2(x(d.dest + len), lanes.bottom()),
        )
        .intersect(lanes);
        if band.width() > 0.0 {
            b.rect(
                band,
                Fill::Solid(Ink::a(ink.accent, if ink.dark { 0.10 } else { 0.08 })),
            );
            for xe in [x(d.dest), x(d.dest + len)] {
                if xe >= lanes.left() && xe <= lanes.right() {
                    b.vline(xe, lanes.top(), lanes.bottom(), b.px(), ink.accent);
                }
            }
        }
    }
}

/// r40:ripple — what the drop will do, in the help line: "Drop · 8 bars → 33.1 · replaces
/// what is there", and the keys that change it.
fn say_landing(app: &CantusApp, ui: &egui::Ui) {
    let Some(d) = app.arrangement.sections.landing.as_ref() else {
        return;
    };
    let p = app.project();
    let name = p.section(d.section).map_or("", |s| s.name.as_str());
    let len = crate::ripple_ui::length_words(p, d.from, d.to);
    let at = crate::ripple_ui::place_words(p, d.dest);
    let what = chrome::word(match (d.how.copy, d.how.insert) {
        _ if d.is_still() => "ripple.drag.still",
        (false, false) => "ripple.drag.move",
        (true, false) => "ripple.drag.copy",
        (false, true) => "ripple.drag.insert",
        (true, true) => "ripple.drag.insert_copy",
    });
    let text = crate::i18n::tf(
        "ripple.drag.tip",
        &[("name", &name), ("len", &len), ("at", &at), ("what", &what)],
    );
    hint::set_text(
        ui.ctx(),
        &text,
        chrome::word(crate::ripple_ui::drag_keys_key(app.settings.section_drag)),
        Caps::NONE,
    );
}

/// The tick under `x`, on the bar unless `free`.
fn bar_at(app: &CantusApp, geo: &TimelineGeometry, x: f32, free: bool) -> Ticks {
    let t = beats_to_ticks(geo.beats(x).max(0.0));
    if free {
        t
    } else {
        let p = app.project();
        let start = crate::views::bars::bar_start(p, t);
        let len = crate::views::bars::bar_len(p, t);
        if (t - start).0 * 2 >= len.0 {
            start + len
        } else {
            start
        }
    }
}

/// The sections' gestures, over the lane's own response and under the markers' tabs.
pub fn input(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    geo: &TimelineGeometry,
    lane: Rect,
    s: &Style,
) {
    let k = s.k;
    let mods = ui.input(|i| i.modifiers);
    let sections = app.project().sections.clone();
    let mut drawn = std::mem::take(&mut app.arrangement.sections.drawn);
    drawn.clear();
    for sec in &sections {
        let r = span(geo, sec, lane).intersect(lane);
        if r.width() <= 0.0 {
            continue;
        }
        drawn.push((sec.id, r));
        let end = Rect::from_min_max(pos2(r.right() - 5.0 * k, r.top()), r.max);
        let resp = ui.interact(r, Id::new(("section", sec.id.0)), Sense::click_and_drag());
        let on_end = resp.hover_pos().is_some_and(|q| end.contains(q));
        if resp.hovered() {
            ui.ctx().set_cursor_icon(if on_end {
                egui::CursorIcon::ResizeHorizontal
            } else {
                egui::CursorIcon::Grab
            });
            let name = sec.name.clone();
            hint::set_text(
                ui.ctx(),
                &name,
                chrome::word(match app.settings.section_drag {
                    crate::ripple_ui::SectionDrag::Insert => "ripple.section.tip",
                    crate::ripple_ui::SectionDrag::Replace => "ripple.section.tip_replace",
                }),
                Caps {
                    menu: true,
                    ..Caps::NONE
                },
            );
        }
        if resp.double_clicked() {
            app.arrangement.sections.rename = Some((sec.id, sec.name.clone()));
        } else if resp.clicked() {
            app.arrangement.sections.selected = Some(sec.id);
        }
        if resp.drag_started_by(egui::PointerButton::Primary) {
            let press = ui.input(|i| i.pointer.press_origin());
            let resize = press.is_some_and(|q| end.contains(q));
            app.arrangement.sections.selected = Some(sec.id);
            app.arrangement.sections.grab = Some((sec.id, sec.clone(), resize));
        }
        if resp.dragged_by(egui::PointerButton::Primary) {
            if let (Some((id, was, resize)), Some(p)) = (
                app.arrangement.sections.grab.clone(),
                resp.interact_pointer_pos(),
            ) {
                if id == sec.id {
                    let press = ui.input(|i| i.pointer.press_origin()).map_or(p.x, |o| o.x);
                    if resize {
                        let mut now = was.clone();
                        let end = bar_at(app, geo, p.x, mods.alt);
                        now.length = (end - was.start).max(Ticks(1));
                        let current = app.project().section(id).cloned();
                        if current.as_ref() != Some(&now) {
                            // Refused where it would overlap: the section stays as it was.
                            app.exec_merging(
                                Command::Arrange(ArrangeCommand::SetSection { section: now }),
                                MergeKey::of(&("section", id.0)),
                            );
                        }
                    } else {
                        // r40:ripple — the bars ride with the pointer; nothing changes yet.
                        let d = beats_to_ticks((p.x - press) / geo.px_per_beat);
                        let dest = bar_at(
                            app,
                            geo,
                            geo.x(ticks_to_beats((was.start + d).max(Ticks::ZERO))),
                            mods.alt,
                        )
                        .max(Ticks::ZERO);
                        app.arrangement.sections.landing = Some(crate::ripple_ui::BarsDrop {
                            section: id,
                            from: was.start,
                            to: was.end(),
                            dest,
                            how: crate::ripple_ui::landing_for(mods, app.settings.section_drag),
                        });
                    }
                }
            }
        }
        if resp.drag_stopped() {
            app.arrangement.sections.grab = None;
            if let Some(d) = app.arrangement.sections.landing.take() {
                app.drop_section_bars(&d);
            }
            app.end_gesture();
        }
        egui::Popup::context_menu(&resp)
            .frame(chrome::menu_frame())
            .show_fit(|ui| section_menu(app, ui, sec.id));
    }
    app.arrangement.sections.drawn = drawn;
    say_landing(app, ui);
    rename(app, ui, geo, lane, s);
}

/// A section's menu.
fn section_menu(app: &mut CantusApp, ui: &mut egui::Ui, id: SectionId) {
    use crate::kit::menu::Item;
    use crate::kit::text::Src;
    let Some(sec) = app.project().section(id).cloned() else {
        return;
    };
    let items = [
        Item::action(Src::Key("arrange.menu.rename")),
        Item::action(Src::Key("arrange.section.select_time")),
        Item::action(Src::Key("arrange.section.loop")),
        // r40:ripple — a drag moves the bars now; the section alone goes where the time
        // selection is (Studio One's Ctrl+Alt drag, as a menu entry).
        Item::Action {
            label: Src::Key("ripple.section.fit"),
            check: crate::kit::menu::Check::None,
            shortcut: None,
            submenu: false,
            enabled: app.time_selection.is_some(),
        },
        Item::Separator,
        Item::action(Src::Key("arrange.section.remove")),
    ];
    match crate::kit::widgets::menu_list(ui, &items, 220.0).1.clicked {
        Some(0) => app.arrangement.sections.rename = Some((id, sec.name.clone())),
        Some(1) => app.set_time_selection(sec.start, sec.end()),
        Some(2) => {
            app.exec(Command::Batch {
                label_key: "cmd.set_loop_region".into(),
                commands: vec![
                    Command::SetLoopRegion {
                        region: Some(cantus_core::LoopRegion {
                            start: sec.start,
                            end: sec.end(),
                        }),
                    },
                    Command::SetLoopEnabled { enabled: true },
                ],
            });
        }
        Some(3) => {
            if let Some((a, b)) = app.time_selection {
                app.exec(Command::Arrange(ArrangeCommand::SetSection {
                    section: Section {
                        start: a,
                        length: b - a,
                        ..sec
                    },
                }));
            }
        }
        Some(5) => {
            app.exec(Command::Arrange(ArrangeCommand::RemoveSection { id }));
            app.arrangement.sections.selected = None;
        }
        _ => return,
    }
    ui.close();
}

/// Add a section over `from..to`, named for its place in the song ("Section 3"), unless
/// another one is there. Returns it, renaming.
pub fn add(app: &mut CantusApp, from: Ticks, to: Ticks) -> Option<SectionId> {
    if to <= from {
        return None;
    }
    let n = app.project().sections.len() + 1;
    let id = SectionId(app.bus.alloc_id());
    let section = Section {
        id,
        start: from,
        length: to - from,
        name: crate::i18n::tf("arrange.section.new_name", &[("n", &n)]),
        color: None,
    };
    let index = app.project().sections.len();
    let name = section.name.clone();
    if app.exec(Command::Arrange(ArrangeCommand::InsertSection {
        index,
        section,
    })) {
        app.arrangement.sections.selected = Some(id);
        app.arrangement.sections.rename = Some((id, name));
        Some(id)
    } else {
        None
    }
}

/// Add a section of four bars from the bar at `at` (the lane's menu), or of the time
/// selection when there is one.
pub fn add_here(app: &mut CantusApp, at: Ticks) -> Option<SectionId> {
    if let Some((a, b)) = app.time_selection.filter(|(a, b)| b > a) {
        return add(app, a, b);
    }
    let p = app.project();
    let start = crate::views::bars::bar_start(p, at);
    let end = crate::views::bars::bars_from(p, start, 4);
    // Up to the next section, if it begins sooner.
    let next = p
        .sections
        .iter()
        .filter(|s| s.start > start)
        .map(|s| s.start)
        .min();
    add(app, start, next.map_or(end, |n| n.min(end)))
}

/// The name editor over a section being renamed.
fn rename(app: &mut CantusApp, ui: &mut egui::Ui, geo: &TimelineGeometry, lane: Rect, s: &Style) {
    let Some((id, _)) = app.arrangement.sections.rename.clone() else {
        return;
    };
    let Some(sec) = app.project().section(id).cloned() else {
        app.arrangement.sections.rename = None;
        return;
    };
    let r = span(geo, &sec, lane).intersect(lane);
    let at = Rect::from_min_max(
        pos2(r.left() + 2.0 * s.k, r.top() + 1.0),
        pos2(r.right().max(r.left() + 90.0 * s.k), r.bottom() - 1.0),
    );
    let Some((_, text)) = app.arrangement.sections.rename.as_mut() else {
        return;
    };
    let out = crate::kit::field::Field::new(Id::new(("section-rename", id.0)))
        .opens_when_shown()
        .show(ui, at, text);
    match out.event {
        Some(crate::kit::field::Event::Commit) => {
            if let Some((_, text)) = app.arrangement.sections.rename.take() {
                let name = text.trim().to_string();
                if !name.is_empty() && name != sec.name {
                    // r46:drum-song — the drum parts' blocks follow the rename (one step).
                    crate::views::drum_blocks::rename_section(app, sec.id, &name);
                }
            }
        }
        Some(crate::kit::field::Event::Cancel) => app.arrangement.sections.rename = None,
        None => {}
    }
}
