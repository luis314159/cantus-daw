//! r46:drum-song — the song blocks' pointer and menus (ADR 0179): a click on a block opens
//! its settings (its groove, *Vary*, *Fill every*, the fill's length, the crash after it);
//! the drum track's menu makes the part from the sections or takes it away; a laid clip's
//! menu puts it back in its block or takes it out.

use super::{layout, library, open_block, set_block, set_open_block};
use crate::app::CantusApp;
use crate::i18n::{t, tf};
use crate::kit::menu::{Check, Item};
use crate::kit::text::{self, Elide, Policy, Role, Src, Text};
use crate::kit::{self, Style};
use crate::views::arrangement::TimelineGeometry;
use cantus_core::drumgroove::FillLength;
use cantus_core::drumsong as ds;
use cantus_core::{ClipId, TrackId};
use egui::{Align2, Id, Order, Rect, Sense, Vec2};

/// The lanes' pointer: a click on a block opens its settings; the settings themselves.
pub fn input(app: &mut CantusApp, ui: &egui::Ui, geo: &TimelineGeometry, lanes: Rect, s: &Style) {
    let shown = layout(app, geo, lanes);
    for blk in &shown {
        let r = blk.rect.intersect(lanes);
        if r.width() <= 1.0 || r.height() <= 1.0 {
            continue;
        }
        let resp = ui.interact(
            r,
            Id::new((
                "drum-block",
                blk.track.0,
                ds::key(&blk.name),
                r.left() as i32,
            )),
            Sense::click(),
        );
        if resp.hovered() {
            kit::hint::set_text(
                ui.ctx(),
                &t("drum_song.block_tip"),
                "",
                kit::hint::Caps::NONE,
            );
        }
        if resp.clicked() {
            set_open_block(ui.ctx(), app, Some((blk.track, blk.name.clone())));
            ui.ctx()
                .data_mut(|d| d.insert_temp(Id::new("drum-blocks-anchor"), r));
        }
    }
    let Some((track, name)) = open_block(ui.ctx(), app) else {
        return;
    };
    // Under the block clicked; else under the first section of its name in view.
    let anchor = ui
        .ctx()
        .data(|d| d.get_temp::<Rect>(Id::new("drum-blocks-anchor")))
        .or_else(|| {
            shown
                .iter()
                .find(|b| b.track == track && ds::key(&b.name) == ds::key(&name))
                .map(|b| b.rect.intersect(lanes))
        })
        .unwrap_or(lanes);
    settings(app, ui.ctx(), track, &name, anchor, s);
}

/// The fill lengths offered, in order.
const LENGTHS: [FillLength; 4] = [
    FillLength::Beat,
    FillLength::Half,
    FillLength::Bar,
    FillLength::TwoBars,
];

fn caption(ui: &mut egui::Ui, words: &str, w: f32, s: &Style) {
    let (r, _) = ui.allocate_exact_size(Vec2::new(w, s.s(24.0)), Sense::hover());
    let tx = Text::new(words, Role::Label, s.t.text_dim)
        .caps(false)
        .align(Align2::LEFT_CENTER)
        .policy(Policy::Elide(Elide::End));
    kit::with_brush(ui.painter(), |b| {
        let _ = text::paint(b, r, &tx, s.tk());
    });
}

/// A block's settings, under it: every change lays the block again (one undo step).
pub fn settings(
    app: &mut CantusApp,
    ctx: &egui::Context,
    track: TrackId,
    name: &str,
    anchor: Rect,
    s: &Style,
) {
    let Some(block) = ds::part_of(app.project(), track)
        .and_then(|p| p.block(name))
        .cloned()
    else {
        set_open_block(ctx, app, None);
        return;
    };
    let label_w = s.s(96.0);
    let lib = library(app);
    let mut close = false;
    let area = egui::Area::new(Id::new("drum-block-settings"))
        .order(Order::Foreground)
        .fixed_pos(egui::pos2(anchor.left(), anchor.bottom() + s.s(6.0)))
        .constrain(true)
        .show(ctx, |ui| {
            egui::Frame::NONE
                .fill(s.t.menu)
                .stroke(egui::Stroke::new(s.s(1.0), s.t.edge))
                .corner_radius(s.r(6.0))
                .inner_margin(12.0 * s.k)
                .show(ui, |ui| {
                    ui.set_max_width(s.s(460.0));
                    let title = tf("drum_song.pop.title", &[("name", &block.name)]);
                    let (r, _) =
                        ui.allocate_exact_size(Vec2::new(s.s(436.0), s.s(22.0)), Sense::hover());
                    let tx = Text::new(&title, Role::Section, s.t.menu_text)
                        .caps(false)
                        .align(Align2::LEFT_CENTER);
                    kit::with_brush(ui.painter(), |b| {
                        let _ = text::paint(b, r, &tx, s.tk());
                    });
                    // The groove: the style's grooves, ‹ › to step through them.
                    let style = block.groove.meta.style.clone();
                    let mut list: Vec<cantus_core::drumgroove::DrumGroove> = lib
                        .all()
                        .iter()
                        .filter(|g| g.meta.style == style && !g.is_fill())
                        .cloned()
                        .collect();
                    if !list.iter().any(|g| g.id == block.groove.id) {
                        list.insert(0, block.groove.clone());
                    }
                    let at = list
                        .iter()
                        .position(|g| g.id == block.groove.id)
                        .unwrap_or(0);
                    // In the interface's language (a saved groove: the name its user typed).
                    let names: Vec<String> =
                        list.iter().map(crate::grooves::display_name).collect();
                    ui.horizontal(|ui| {
                        caption(ui, &t("drum_song.pop.groove"), label_w, s);
                        let (resp, c) = kit::widgets::menu_field(
                            ui,
                            &names[at],
                            true,
                            false,
                            &t("drum_song.pop.groove"),
                            330.0,
                        );
                        let step = if c.prev {
                            Some(at + list.len() - 1)
                        } else if c.next {
                            Some(at + 1)
                        } else {
                            None
                        };
                        if let Some(i) = step {
                            let g = list[i % list.len()].clone();
                            set_block(app, track, &block.name, |b| b.groove = g);
                        }
                        if c.open {
                            ui.ctx().data_mut(|d| {
                                d.insert_temp(Id::new("drum-block-groove-list"), true)
                            });
                        }
                        let open_list = ui
                            .ctx()
                            .data(|d| d.get_temp::<bool>(Id::new("drum-block-groove-list")))
                            .unwrap_or(false);
                        if open_list {
                            egui::Popup::menu(&resp)
                                .frame(egui::Frame::NONE)
                                .show(|ui| {
                                    let items: Vec<Item<'_>> = list
                                        .iter()
                                        .zip(&names)
                                        .map(|(g, name)| Item::Action {
                                            label: Src::Str(name),
                                            check: Check::Radio(g.id == block.groove.id),
                                            shortcut: None,
                                            submenu: false,
                                            enabled: true,
                                        })
                                        .collect();
                                    // A style with many saved grooves scrolls, inside the
                                    // window (the review's C9).
                                    let room = list_room(ui.ctx().content_rect().height(), s);
                                    let clicks = egui::ScrollArea::vertical()
                                        .max_height(room)
                                        .show(ui, |ui| kit::widgets::menu_list(ui, &items, 330.0).1)
                                        .inner;
                                    if let Some(i) = clicks.clicked {
                                        let g = list[i].clone();
                                        set_block(app, track, &block.name, |b| b.groove = g);
                                        ui.ctx().data_mut(|d| {
                                            d.remove::<bool>(Id::new("drum-block-groove-list"))
                                        });
                                        ui.close();
                                    }
                                });
                        }
                    });
                    // Vary: −3 … +3.
                    ui.horizontal(|ui| {
                        caption(ui, &t("drum_song.pop.vary"), label_w, s);
                        let words: Vec<String> = (-ds::VARY_MAX..=ds::VARY_MAX)
                            .map(|v| {
                                if v > 0 {
                                    format!("+{v}")
                                } else {
                                    v.to_string()
                                }
                            })
                            .collect();
                        let labels: Vec<Src<'_>> = words.iter().map(|w| Src::Str(w)).collect();
                        let mut sel = (block.vary + ds::VARY_MAX) as usize;
                        if kit::widgets::segmented(
                            ui,
                            &mut sel,
                            &labels,
                            &t("drum_song.pop.vary_tip"),
                            330.0,
                        )
                        .changed()
                        {
                            let v = sel as i8 - ds::VARY_MAX;
                            set_block(app, track, &block.name, |b| b.vary = v);
                        }
                    });
                    ui.horizontal(|ui| {
                        caption(ui, "", label_w, s);
                        caption(ui, &t("drum_song.pop.simpler"), s.s(165.0), s);
                        let (r, _) = ui
                            .allocate_exact_size(Vec2::new(s.s(165.0), s.s(16.0)), Sense::hover());
                        let tx = Text::key("drum_song.pop.busier", Role::Label, s.t.text_dim)
                            .caps(false)
                            .align(Align2::RIGHT_CENTER);
                        kit::with_brush(ui.painter(), |b| {
                            let _ = text::paint(b, r, &tx, s.tk());
                        });
                    });
                    // Fill every: no, 4, 8 bars.
                    ui.horizontal(|ui| {
                        caption(ui, &t("drum_song.pop.fill_every"), label_w, s);
                        let labels = [
                            Src::Key("drum_song.pop.fill_no"),
                            Src::Key("drum_song.pop.fill_4"),
                            Src::Key("drum_song.pop.fill_8"),
                        ];
                        let mut sel = ds::FILL_EVERY
                            .iter()
                            .position(|e| *e == block.fill.every)
                            .unwrap_or(0);
                        if kit::widgets::segmented(
                            ui,
                            &mut sel,
                            &labels,
                            &t("drum_song.pop.fill_every"),
                            330.0,
                        )
                        .changed()
                        {
                            let e = ds::FILL_EVERY[sel];
                            set_block(app, track, &block.name, |b| b.fill.every = e);
                        }
                    });
                    if block.fill.every > 0 {
                        ui.horizontal(|ui| {
                            caption(ui, &t("drum_song.pop.length"), label_w, s);
                            let labels = [
                                Src::Key("drum_song.len.beat"),
                                Src::Key("drum_song.len.half"),
                                Src::Key("drum_song.len.bar"),
                                Src::Key("drum_song.len.2bars"),
                            ];
                            let mut sel = LENGTHS
                                .iter()
                                .position(|l| *l == block.fill.length)
                                .unwrap_or(2);
                            if kit::widgets::segmented(
                                ui,
                                &mut sel,
                                &labels,
                                &t("drum_song.pop.length"),
                                330.0,
                            )
                            .changed()
                            {
                                let l = LENGTHS[sel];
                                set_block(app, track, &block.name, |b| b.fill.length = l);
                            }
                        });
                        ui.horizontal(|ui| {
                            caption(ui, "", label_w, s);
                            let mut on = block.fill.crash;
                            if kit::widgets::led_button(
                                ui,
                                &mut on,
                                Src::Key("drum_song.pop.crash"),
                                &t("drum_song.pop.crash"),
                                330.0,
                            )
                            .changed()
                            {
                                set_block(app, track, &block.name, |b| b.fill.crash = on);
                            }
                        });
                        if block.fills.is_empty() {
                            caption(ui, &t("drum_song.pop.no_fills"), s.s(436.0), s);
                        }
                    }
                    // Hand edits and deleted clips in this block: all laid again at once.
                    let edits = ds::part_of(app.project(), track)
                        .map(|p| ds::block_edits(app.project(), p, &block.name).len())
                        .unwrap_or(0);
                    if edits > 0 {
                        let word = tf("drum_song.pop.back_all", &[("n", &edits)]);
                        if super::super::workspace_widgets::button(ui, Src::Str(&word), 0.0, true)
                            .clicked()
                        {
                            super::block_back(app, track, &block.name);
                        }
                    }
                    if super::super::workspace_widgets::button(
                        ui,
                        Src::Key("drum_song.pop.done"),
                        0.0,
                        true,
                    )
                    .clicked()
                    {
                        close = true;
                    }
                });
        });
    // A press outside the settings and their block closes them — not one on a list they
    // opened (a layer of its own over the rest).
    let pressed_out = ctx.input(|i| i.pointer.any_pressed())
        && ctx.pointer_interact_pos().is_some_and(|p| {
            !area.response.rect.contains(p)
                && !anchor.contains(p)
                && ctx
                    .layer_id_at(p)
                    .is_none_or(|l| l.order == Order::Background || l.order == Order::Middle)
        });
    if close || pressed_out || ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        set_open_block(ctx, app, None);
    }
}

/// The drum track's menu: *Drum part from sections…*, and *Remove the drum part*.
pub fn track_menu(app: &mut CantusApp, ui: &mut egui::Ui, id: TrackId) -> bool {
    let Some(tr) = app.project().track(id) else {
        return false;
    };
    if !super::super::drum_grid::is_kit(tr) {
        return false;
    }
    let has = ds::part_of(app.project(), id).is_some();
    let mut items = vec![
        Item::Band(Src::Key("drum_song.menu_band")),
        Item::Action {
            label: Src::Key("drum_song.menu_make"),
            check: Check::None,
            shortcut: None,
            submenu: false,
            enabled: !app.project().sections.is_empty(),
        },
    ];
    if has {
        items.push(Item::Action {
            label: Src::Key("drum_song.menu_remove"),
            check: Check::None,
            shortcut: None,
            submenu: false,
            enabled: true,
        });
    }
    match kit::widgets::menu_list(ui, &items, 240.0).1.clicked {
        Some(1) => {
            super::make_part(app, id);
            ui.close();
            true
        }
        Some(2) => {
            super::remove_part(app, id);
            ui.close();
            true
        }
        _ => false,
    }
}

/// A laid clip's menu: *Back to the block's groove* (when edited by hand), *Take out of the
/// block*.
pub fn clip_menu(app: &mut CantusApp, ui: &mut egui::Ui, (track, clip): (TrackId, ClipId)) -> bool {
    let Some(part) = ds::part_of(app.project(), track) else {
        return false;
    };
    if part.laid_of(clip).is_none() {
        return false;
    }
    let edited = super::edited(app.project(), track, clip);
    let items = [
        Item::Band(Src::Key("drum_song.menu_band")),
        Item::Action {
            label: Src::Key("drum_song.clip_back"),
            check: Check::None,
            shortcut: None,
            submenu: false,
            enabled: edited,
        },
        Item::Action {
            label: Src::Key("drum_song.clip_out"),
            check: Check::None,
            shortcut: None,
            submenu: false,
            enabled: true,
        },
    ];
    match kit::widgets::menu_list(ui, &items, 240.0).1.clicked {
        Some(1) => {
            super::back_to_block(app, track, clip);
            ui.close();
            true
        }
        Some(2) => {
            super::take_out(app, track, clip);
            ui.close();
            true
        }
        _ => false,
    }
}

/// The most a block's groove list may take of the window's height before it scrolls.
pub fn list_room(screen_h: f32, s: &Style) -> f32 {
    (screen_h * 0.6).max(s.s(120.0))
}
