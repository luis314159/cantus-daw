//! The calm drum grid's toolbar (round 48, ADR 0185; the owner's «Filas serenas»): three
//! captioned groups — *Draw* (the tool, note repeat), *Snap* (the grid, Snap), *View* (the
//! ghosts, Fold, the key) — the notes' count and Quantize at the right, and everything else
//! round 47's row of seventeen keys held in the "⋯" menu: the technique brush, the stroke
//! brush, playing techniques live, By piece, + Row, the key's two switches, the score, zoom.

use super::{calm, scale, tech, Tool, Toolbar};
use crate::app::CantusApp;
use crate::i18n::{t, tf};
use crate::keymap::Action;
use crate::kit;
use crate::kit::menu::{Check, Item};
use crate::kit::popup_fit::PopupFit as _; // r51:window — issue #6
use crate::kit::text::{self, Role, Src, Text};
use crate::kit::Style;
use crate::theme;
use crate::views::clips_chrome::fold;
use crate::views::{drum_grid, drum_grid_groups as gg};
use cantus_core::{ClipId, TrackId};
use egui::{pos2, Align2, Id, Rect, Sense, Ui};

/// Where the "⋯" menu's key was last drawn (the tests and the shots aim by it), in the
/// context's temporary memory.
pub const MORE_KEY: &str = "drum-bar-more";

/// A page of the "⋯" menu.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
enum Page {
    #[default]
    Main,
    Technique,
    Stroke,
    Live,
    AddRow,
}

/// The toolbar; returns its foot (the rows start there).
pub(super) fn toolbar(app: &mut CantusApp, ui: &mut Ui, track: TrackId, clip: ClipId) -> f32 {
    let id = ui.id().with("pianoroll-toolbar");
    let mut bar = Toolbar::tall(ui, calm::TOOLBAR_H);
    let foot = bar.rect.bottom();
    // The right end: the "⋯" menu, Quantize, the count (from the right).
    if let Some(r) = bar.menu_right(ui, id.with("menu"), || t("pianoroll.menu")) {
        ui.ctx()
            .data_mut(|d| d.insert_temp(Id::new(MORE_KEY), r.rect));
        let page = id.with("drum-more-page");
        if r.clicked() {
            ui.ctx().data_mut(|d| d.insert_temp(page, Page::Main));
        }
        egui::Popup::menu(&r)
            .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
            .show_fit(|ui| more(app, ui, page, track, clip));
    }
    let keys = app.keymap.display_for(Action::Quantize);
    let quant = bar.word_right(ui, id.with("quantize"), &t("menu.quantize"), || {
        if keys.is_empty() {
            t("menu.quantize")
        } else {
            format!("{} ({keys})", t("menu.quantize"))
        }
    });
    if quant.is_some_and(|r| r.clicked()) {
        app.quantize_selection();
    }
    super::head_readout(app, ui, &mut bar, track, clip);
    // The left: the panel's mark, the clip.
    if let Some(r) = bar.take_left(26.0, 20.0) {
        mark(ui, r, id.with("mark"));
    }
    clip_field(app, ui, &mut bar, id, track, clip);
    // Draw.
    caption(ui, &mut bar, "drum_look.bar.draw");
    let set = Tool::ALL.map(|t| (t.icon(), t.label_key()));
    let chosen = Tool::ALL
        .iter()
        .position(|t| *t == app.piano_roll.tool)
        .unwrap_or(0);
    if let Some(i) = bar.one_tool(ui, id.with("tools"), &set, chosen, |i| {
        super::tool_tip(app, Tool::ALL[i])
    }) {
        app.piano_roll.tool = Tool::ALL[i];
    }
    tech::repeat_field(app, ui, &mut bar, id);
    // Snap.
    caption(ui, &mut bar, "drum_look.bar.snap");
    super::grid_field(app, ui, &mut bar, id, None, 64.0);
    super::snap_key(app, ui, &mut bar, id);
    // View.
    caption(ui, &mut bar, "drum_look.bar.view");
    super::ghosts_key(app, ui, &mut bar, id);
    if let Some(folded) = calm::rows::fold_state(app, track) {
        let r = bar.led(ui, id.with("fold"), folded, "notefx.fold", 58.0, || {
            t("drum_look.fold_tip")
        });
        if r.is_some_and(|r| r.clicked()) {
            calm::rows::fold_all(app, track);
        }
    }
    scale::key_field(app, ui, &mut bar, id, None, 116.0);
    app.piano_roll.bar_fold = bar.fold();
    foot
}

/// The panel's mark: its glyph, its name in the tooltip.
fn mark(ui: &mut Ui, r: Rect, id: Id) {
    let s = Style::current();
    let resp = ui.interact(r, id, Sense::hover());
    let resp = crate::views::hint::said_with(resp, || t("pianoroll.title"));
    let _ = resp;
    kit::with_brush(ui.painter(), |b| {
        b.register(r, "view_title", &[kit::Tok::Text], &[]);
        let g = Rect::from_center_size(r.center(), egui::Vec2::splat(s.s(16.0)));
        let ink = crate::views::room::Room::of(&s.t).ink1;
        kit::glyph::paint(b, g, kit::glyph::Glyph::PianoRoll, ink);
    });
}

/// The clip's field: the track's name › the clip's, its menu.
fn clip_field(
    app: &mut CantusApp,
    ui: &mut Ui,
    bar: &mut Toolbar,
    id: Id,
    track: TrackId,
    clip: ClipId,
) {
    let r = {
        let a: &CantusApp = app;
        let clip_name = super::clip_of(a, track, clip)
            .map(|c| c.name.as_str())
            .unwrap_or("");
        let (track_name, stripe) = a
            .project()
            .track(track)
            .map(|t| (t.name.as_str(), theme::track_color(t.color)))
            .unwrap_or(("", Style::current().t.text_dim));
        bar.clip_menu(ui, id.with("clip"), stripe, track_name, clip_name, || {
            t("pianoroll.clip_menu.tip")
        })
    };
    if let Some(r) = r {
        egui::Popup::menu(&r)
            .frame(egui::Frame::NONE)
            .show_fit(|ui| super::clip_menu(app, ui, track, clip));
    }
}

/// A group's caption after a hairline; the first thing a short row drops.
fn caption(ui: &Ui, bar: &mut Toolbar, key: &'static str) {
    let s = Style::current();
    let ink = calm::Room::of(&s).soft;
    let tx = Text::key(key, Role::Micro, ink).align(Align2::LEFT_CENTER);
    let w = text::measure(ui.ctx(), &tx, s.tk()).x / s.k;
    let Some(r) = bar.take_left_until(w + 14.0, 20.0, fold::WORDS) else {
        return;
    };
    kit::with_brush(ui.painter(), |b| {
        b.register(
            r,
            "toolbar_caption",
            &[kit::Tok::Toolbar, kit::Tok::Edge],
            &[],
        );
        let x = b.snap_mid(r.left() + s.s(2.0));
        let line = kit::color::with_alpha(s.t.edge, 0.5);
        b.vline(x, r.top(), r.bottom(), b.px(), line);
        let tr = Rect::from_min_max(pos2(r.left() + s.s(10.0), r.top()), r.max);
        let _ = text::paint(b, tr.expand2(egui::vec2(s.s(2.0), 0.0)), &tx, s.tk());
    });
}

/// One entry of the menu's own band.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum Pick {
    Open(Page),
    ByPiece,
    ScaleLight,
    ScaleSnap,
    Score,
    Zoom,
}

struct Row {
    words: String,
    check: Check,
    submenu: bool,
    pick: Option<Pick>,
}

impl Row {
    fn item(&self) -> Item<'_> {
        if self.pick.is_none() {
            return Item::Band(Src::Str(&self.words));
        }
        Item::Action {
            label: Src::Str(&self.words),
            check: self.check,
            shortcut: None,
            submenu: self.submenu,
            enabled: true,
        }
    }
}

/// The menu's own rows for `track`: what the calm toolbar moved out of the row.
fn own_rows(app: &mut CantusApp, track: TrackId) -> Vec<Row> {
    let mut v: Vec<Row> = Vec::new();
    let mut push = |words: String, check: Check, submenu: bool, pick: Option<Pick>| {
        v.push(Row {
            words,
            check,
            submenu,
            pick,
        });
    };
    let on = |x: bool| if x { Check::On } else { Check::Off };
    let prof = tech::profile(app, track);
    let pieces = app.project().track(track).and_then(gg::pieces);
    let grouped = pieces
        .as_ref()
        .is_some_and(|p| p.iter().any(|p| p.strokes.len() > 1));
    let by_piece = app.settings.roll.drum_by_piece;
    push(t("drum_look.bar.draw"), Check::None, false, None);
    if !prof.techs.is_empty() {
        let map = app
            .project()
            .track(track)
            .and_then(|t| t.tech_map.as_deref().cloned());
        let now = tech::brush(app, track).map_or_else(
            || t("roll.brush.none"),
            |b| tech::tech_name(b, map.as_ref()),
        );
        let words = format!("{}: {now}", t("roll.brush"));
        push(words, Check::None, true, Some(Pick::Open(Page::Technique)));
    }
    if grouped && by_piece {
        let now = app.settings.roll.drum_stroke.clone();
        let name = gg::kit_strokes(pieces.as_deref().unwrap_or_default())
            .into_iter()
            .find(|(id, _)| *id == now)
            .map_or_else(|| t("drum_song.stroke_main"), |(_, n)| n);
        let words = tf("drum_song.stroke_word", &[("name", &name)]);
        push(words, Check::None, true, Some(Pick::Open(Page::Stroke)));
    }
    if !prof.techs.is_empty() {
        let words = t("roll_views.live");
        push(words, Check::None, true, Some(Pick::Open(Page::Live)));
    }
    push(t("pianoroll.rows"), Check::None, false, None);
    if grouped {
        let words = t("drum_song.by_piece");
        push(words, on(by_piece), false, Some(Pick::ByPiece));
    }
    let all = app.project().track(track).is_some_and(|t| t.score.all_rows);
    if !all && !drum_grid::missing(app, track).is_empty() {
        let words = t("roll_views.add_row");
        push(words, Check::None, true, Some(Pick::Open(Page::AddRow)));
    }
    push(t("notefx.key"), Check::None, false, None);
    let key = app.project().key.is_some();
    let light = key && app.notefx.highlight;
    push(
        t("notefx.highlight"),
        on(light),
        false,
        Some(Pick::ScaleLight),
    );
    let snap = key && app.notefx.snap;
    push(t("notefx.snap"), on(snap), false, Some(Pick::ScaleSnap));
    push(t("drum_look.bar.view"), Check::None, false, None);
    let open = app.score.split_open;
    push(t("score.show"), on(open), false, Some(Pick::Score));
    push(t("drum_look.zoom"), Check::None, false, Some(Pick::Zoom));
    v
}

/// The "⋯" menu: round 47's (every note, quantize, the octaves, Snap, the ghosts, All rows,
/// the maps…), then what the toolbar no longer holds, each of several choices on a page.
fn more(app: &mut CantusApp, ui: &mut Ui, page_id: Id, track: TrackId, clip: ClipId) {
    let page = ui
        .ctx()
        .data(|d| d.get_temp::<Page>(page_id))
        .unwrap_or_default();
    if page != Page::Main {
        // A page's first row goes back.
        let back = t("automodes.lane.back");
        let (_, c) = kit::widgets::menu_list(ui, &[Item::action(Src::Str(&back))], 200.0);
        if c.clicked.is_some() {
            ui.ctx().data_mut(|d| d.insert_temp(page_id, Page::Main));
            return;
        }
    }
    let done = match page {
        Page::Main => {
            main_page(app, ui, page_id, track, clip);
            return;
        }
        Page::Technique => {
            let prof = tech::profile(app, track);
            let map = app
                .project()
                .track(track)
                .and_then(|t| t.tech_map.as_deref().cloned());
            let now = tech::brush(app, track);
            let pick = tech::brush_menu(ui, &prof, map.as_ref(), now);
            if let Some(pick) = pick {
                tech::set_brush(app, track, pick);
            }
            pick.is_some()
        }
        Page::Stroke => stroke_page(app, ui, track),
        Page::Live => crate::live_tech::menu(app, ui, track),
        Page::AddRow => {
            let rows = drum_grid::missing(app, track);
            let items: Vec<Item<'_>> = rows
                .iter()
                .map(|r| Item::action(Src::Str(&r.name)))
                .collect();
            let (_, c) = kit::widgets::menu_list(ui, &items, 220.0);
            if let Some(r) = c.clicked.and_then(|i| rows.get(i)) {
                drum_grid::add_piece(app, track, r.key);
            }
            c.clicked.is_some()
        }
    };
    if done {
        ui.close();
    }
}

fn main_page(app: &mut CantusApp, ui: &mut Ui, page_id: Id, track: TrackId, clip: ClipId) {
    for (action, key) in [
        (Action::SelectAll, "menu.select_all"),
        // r51:window — the rows' colours are their families': the same colour is the same
        // family (board W15's «Same colour»).
        (Action::SelectSameColor, "action.select-same-color"),
        (Action::InvertSelection, "action.invert-selection"),
        (Action::Quantize, "menu.quantize"),
        (Action::TransposeOctaveUp, "action.transpose-octave-up"),
        (Action::TransposeOctaveDown, "action.transpose-octave-down"),
    ] {
        if crate::views::arrangement::action_item(app, ui, action, key) {
            ui.close();
        }
    }
    if super::overflow_menu(app, ui, track) {
        ui.close();
    }
    if crate::views::grooves_save::menu_row(app, ui, track, clip, true) {
        ui.close();
    }
    let rows = own_rows(app, track);
    let items: Vec<Item<'_>> = rows.iter().map(Row::item).collect();
    let (_, c) = kit::widgets::menu_list(ui, &items, 220.0);
    let Some(pick) = c.clicked.and_then(|i| rows.get(i)).and_then(|r| r.pick) else {
        return;
    };
    match pick {
        Pick::Open(p) => {
            ui.ctx().data_mut(|d| d.insert_temp(page_id, p));
            return;
        }
        Pick::ByPiece => {
            let on = app.settings.roll.drum_by_piece;
            gg::set_by_piece(app, !on);
        }
        Pick::ScaleLight | Pick::ScaleSnap if app.project().key.is_none() => {
            // No key yet: the switch asks for one first.
            let at = Rect::from_min_size(ui.max_rect().left_top(), egui::vec2(1.0, 1.0));
            app.notefx.key_menu = Some(at);
        }
        Pick::ScaleLight => app.notefx.highlight = !app.notefx.highlight,
        Pick::ScaleSnap => app.notefx.snap = !app.notefx.snap,
        Pick::Score => app.score.split_open = !app.score.split_open,
        Pick::Zoom => super::zoom_to_notes(app, track, clip),
    }
    ui.close();
}

/// The stroke brush: what a note drawn on a folded piece's row becomes.
fn stroke_page(app: &mut CantusApp, ui: &mut Ui, track: TrackId) -> bool {
    let pieces = app
        .project()
        .track(track)
        .and_then(gg::pieces)
        .unwrap_or_default();
    let now = app.settings.roll.drum_stroke.clone();
    let mut strokes = vec![(String::new(), t("drum_song.stroke_main"))];
    strokes.extend(gg::kit_strokes(&pieces));
    let items: Vec<Item<'_>> = strokes
        .iter()
        .map(|(id, name)| Item::Action {
            label: Src::Str(name),
            check: Check::Radio(*id == now),
            shortcut: None,
            submenu: false,
            enabled: true,
        })
        .collect();
    let (_, c) = kit::widgets::menu_list(ui, &items, 200.0);
    if let Some((id, _)) = c.clicked.and_then(|i| strokes.get(i)) {
        gg::set_stroke(app, id);
    }
    c.clicked.is_some()
}
