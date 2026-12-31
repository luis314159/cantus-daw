//! The top bar's menus block (ADR 0052; round 39, `dir-a`'s phase B): the mark, the menus
//! over the project's name and its summary, in four forms as the bar narrows — full,
//! compact (no summary), minimal (the mark, a ≡ key that holds every menu, the name on the
//! bar's centre line) and bare (the mark and ≡). The project's name is renamed in place: a
//! click on it opens the kit's field there (`title`), drawn after the bar's words.

use super::layout::Brand;
use super::paint::{self as p, ink1, ink2, ink3};
use super::{title, Style};
use crate::app::CantusApp;
use crate::i18n::{t, tf};
use crate::kit::color::{shade, with_alpha};
use crate::kit::glyph::Glyph;
use crate::kit::popup_fit::PopupFit as _; // r51:window — issue #6
use crate::kit::text::Role;
use crate::kit::{with_brush, Fill, State};
use crate::views;
use crate::views::workspace::Pane;
use egui::{Align2, Id, Pos2, Rect, Sense, Ui, Vec2};
use std::cell::RefCell;

/// The mark's side, and where the menus start after it, at 100 %.
pub const MARK: f32 = 24.0;
pub const LOGO_W: f32 = 34.0;
/// The space between two menus' words, and the ≡ key's width.
const MENU_GAP: f32 = 13.0;
const MENU_KEY: f32 = 28.0;
/// The most the name and the summary take before they elide (their whole in the hint).
const NAME_MAX: f32 = 200.0;
const SUMMARY_MAX: f32 = 180.0;
/// What the song's tuning may add to the summary (r42:tuning-face).
const TUNING_MAX: f32 = 260.0;

thread_local! {
    /// The project's name and its dirty mark, rebuilt in place each frame.
    static NAME: RefCell<String> = RefCell::new(String::with_capacity(64));
}

const MENUS: [&str; 6] = [
    "menu.file",
    "menu.edit",
    "menu.clip",
    "menu.view",
    "ship.menu.options",
    "menu.help",
];

/// The gap between a bar's word and its open menu, in points.
const BAR_MENU_GAP: f32 = 2.0;

/// The menus' words: 12 Regular in ink 2, in title case (`dir-a`).
const MENU_PX: f32 = 12.0;

fn menu_word_width(ctx: &egui::Context, s: &Style, key: &str) -> f32 {
    p::measure_key(ctx, key, Role::Body, MENU_PX, s)
}

/// The menus' width in a row, their gaps between them.
pub fn left_widths(ctx: &egui::Context, s: &Style) -> f32 {
    let words: f32 = MENUS.iter().map(|k| menu_word_width(ctx, s, k)).sum();
    words + MENU_GAP * s.k * (MENUS.len() - 1) as f32
}

/// The name as the bar shows it (with the unsaved mark) into `out`.
fn name_into(app: &CantusApp, out: &mut String) {
    out.clear();
    out.push_str(&app.project().name);
    if app.bus.is_dirty() {
        out.push_str(" \u{2022}");
    }
}

/// The summary under the name, made again only when the song's facts change; `f` gets the
/// whole line and where its tuning part begins (its length without it).
fn with_summary_parts<R>(app: &CantusApp, f: impl FnOnce(&str, usize) -> R) -> R {
    SUMMARY.with(|c| {
        let mut c = c.borrow_mut();
        let pr = app.project();
        // r42:tuning-face — the tuning; round 44: the language too (switching it left the
        // last language's words on the bar until the song changed).
        let tuning = views::tuning::words::summary_key(pr);
        let key = (
            pr.tracks.len(),
            pr.strips.len(),
            pr.content_end().0,
            tuning,
            crate::i18n::locale(),
        );
        if c.0 != Some(key) {
            c.0 = Some(key);
            let (line, base) = summary_parts(app);
            c.1 = line;
            c.2 = base;
        }
        f(&c.1, c.2)
    })
}

/// The summary under the name, whole.
fn with_summary<R>(app: &CantusApp, f: impl FnOnce(&str) -> R) -> R {
    with_summary_parts(app, |w, _| f(w))
}

/// r42 fix-ui (review ui#17): the longest form of `full` that `fits` — the whole line, then
/// without its last " · " part, and so on down to the song's own line (`full[..base]`):
/// the tuning's parts go whole, never cut to "A4…". The song's line itself is elided by
/// the painter as before when even it does not fit.
pub fn fit_summary(full: &str, base: usize, fits: impl Fn(&str) -> bool) -> &str {
    let base = base.min(full.len());
    let mut end = full.len();
    loop {
        if end <= base || fits(&full[..end]) {
            return &full[..end.max(base)];
        }
        end = match full[base..end].rfind(" \u{b7} ") {
            Some(i) => base + i,
            None => base,
        };
    }
}

/// The menus block's width in each form ([`Brand`] order: full, compact, minimal, bare).
pub fn brand_widths(app: &CantusApp, ctx: &egui::Context, s: &Style) -> [f32; 4] {
    let k = s.k;
    let menus = left_widths(ctx, s);
    let name = NAME.with(|n| {
        let mut n = n.borrow_mut();
        name_into(app, &mut n);
        p::measure(ctx, &n, Role::Title, 13.0, s).min(NAME_MAX * k)
    });
    // r42:tuning-face — a song in a tuning of its own says it too (ADR 0155 §5), whole.
    let most = SUMMARY_MAX
        + if app.project().tuning.is_default() {
            0.0
        } else {
            TUNING_MAX
        };
    let summary = with_summary(app, |w| p::measure(ctx, w, Role::Label, 11.0, s)).min(most * k);
    let mark = (MARK + 8.0 + MENU_KEY + 8.0) * k;
    [
        // The name is painted one point wider than measured (`name_line`), the summary
        // after it: the full form holds both whole (r42:tuning-face — a tuned song's longer
        // line lost "A415" to an ellipsis by that point).
        (LOGO_W * k + menus.max(name + 1.0 + 8.0 * k + summary)).ceil(),
        (LOGO_W * k + menus.max(name)).ceil(),
        (mark + name).ceil(),
        (mark - 8.0 * k).ceil(),
    ]
}

/// The menus block in `rect` (the bar's height) in `form`. Returns the name's line, where
/// the rename field goes (drawn last).
pub fn left_block(
    app: &mut CantusApp,
    ui: &mut Ui,
    rect: Rect,
    form: Brand,
    s: &Style,
) -> Option<Rect> {
    let k = s.k;
    let top = rect.top();
    let logo_r = Rect::from_min_size(
        Pos2::new(rect.left(), top + (rect.height() - MARK * k) * 0.5),
        Vec2::splat(MARK * k),
    );
    views::workspace_widgets::paint_logo(ui.painter(), logo_r, app.appearance.logo, &s.t);
    let mid = rect.center().y;
    match form {
        Brand::Full | Brand::Compact => {
            // Menus on the upper line (baseline 19 of 44), the name under them (36).
            let x = rect.left() + LOGO_W * k;
            let menu_r = Rect::from_min_max(
                Pos2::new(x, mid - 17.0 * k),
                Pos2::new(rect.right(), mid - 1.0 * k),
            );
            menus(app, ui, menu_r, s);
            let line = Rect::from_min_max(
                Pos2::new(x, mid + 1.0 * k),
                Pos2::new(rect.right(), mid + 17.0 * k),
            );
            name_line(app, ui, line, form == Brand::Full, s);
            Some(line)
        }
        Brand::Minimal | Brand::Bare => {
            let kr = Rect::from_min_size(
                Pos2::new(logo_r.right() + 8.0 * k, mid - 12.0 * k),
                Vec2::new(MENU_KEY * k, 24.0 * k),
            );
            menu_key(app, ui, kr, s);
            if form == Brand::Bare {
                return None;
            }
            let line = Rect::from_min_max(
                Pos2::new(kr.right() + 8.0 * k, mid - 9.0 * k),
                Pos2::new(rect.right(), mid + 9.0 * k),
            );
            name_line(app, ui, line, false, s);
            Some(line)
        }
    }
}

/// The name (13 Medium, ink 1) and, when `summary`, the song's summary after it (11, ink 3).
fn name_line(app: &CantusApp, ui: &Ui, line: Rect, summary: bool, s: &Style) {
    if title::naming(app) {
        return;
    }
    let ctx = ui.ctx().clone();
    NAME.with(|n| {
        let mut n = n.borrow_mut();
        name_into(app, &mut n);
        let nw = p::measure(&ctx, &n, Role::Title, 13.0, s).min(line.width());
        with_brush(ui.painter(), |b| {
            let nr = Rect::from_min_size(line.min, Vec2::new(nw + 1.0, line.height()));
            p::words(
                b,
                nr,
                &n,
                Role::Title,
                13.0,
                ink1(s),
                Align2::LEFT_CENTER,
                s,
            );
            if summary {
                let sr =
                    Rect::from_min_max(Pos2::new(nr.right() + 8.0 * s.k, line.top()), line.max);
                if sr.width() > 20.0 * s.k {
                    with_summary_parts(app, |full, base| {
                        // The tuning's parts go whole when the room is short (review ui#17).
                        let w = fit_summary(full, base, |w| {
                            p::measure(&ctx, w, Role::Label, 11.0, s) <= sr.width()
                        });
                        p::words(b, sr, w, Role::Label, 11.0, ink3(s), Align2::LEFT_CENTER, s)
                    });
                }
            }
        });
    });
}

/// The menu words: each opening its menu, the open one and the hovered one lifted.
fn menus(app: &mut CantusApp, ui: &mut Ui, r: Rect, s: &Style) {
    view_page_forget_when_closed(ui.ctx()); // r46:grooves
    let k = s.k;
    let mut x = r.left() - MENU_GAP * k * 0.5;
    // r51:window (GitHub issue #6) — with one of the bar's menus open, the pointer on another
    // word opens that one, as Windows' menu bars and FL's do (File → Edit → Clip).
    let popup_id = |i: usize| egui::Id::new(("toolbar-menu", i)).with("popup");
    let any_open = (0..MENUS.len()).any(|i| egui::Popup::is_id_open(ui.ctx(), popup_id(i)));
    for (i, key) in MENUS.iter().enumerate() {
        let w = menu_word_width(ui.ctx(), s, key) + MENU_GAP * k;
        let rect = Rect::from_min_size(Pos2::new(x, r.top()), Vec2::new(w, r.height()));
        x += w;
        if rect.right() > r.right() + MENU_GAP * k {
            break;
        }
        let resp = ui.interact(rect, Id::new(("toolbar-menu", i)), Sense::click());
        // The help line (round 39, ADR 0109): which menu this word opens.
        if resp.hovered() {
            crate::kit::hint::set_text(
                ui.ctx(),
                &tf("ux.hint.menu", &[("menu", &t(key))]),
                "",
                crate::kit::hint::Caps {
                    menu: true,
                    ..crate::kit::hint::Caps::NONE
                },
            );
        }
        let mut open = egui::Popup::is_id_open(ui.ctx(), egui::Popup::default_response_id(&resp));
        let switched = any_open && !open && resp.hovered();
        if switched {
            // (One popup is open at a time: opening this one closes the other.)
            egui::Popup::open_id(ui.ctx(), popup_id(i));
            open = true;
        }
        debug_assert_eq!(popup_id(i), egui::Popup::default_response_id(&resp));
        let build = open || resp.clicked();
        with_brush(ui.painter(), |b| {
            if resp.hovered() || open {
                b.rrect(
                    b.snap_rect(rect.shrink2(Vec2::new(2.0 * k, 0.0))),
                    s.r(3.0),
                    Fill::Solid(with_alpha(s.t.text, if open { 0.12 } else { 0.07 })),
                );
            }
            let ink = if resp.hovered() || open {
                ink1(s)
            } else {
                ink2(s)
            };
            p::words_key(
                b,
                rect,
                key,
                Role::Body,
                MENU_PX,
                ink,
                Align2::CENTER_CENTER,
                s,
            );
        });
        // A closed menu costs nothing: its popup is built only while it shows.
        if build {
            // Always under its word (ADR 0110): a menu taller than the room there scrolls in
            // it. fx/final's menu audit: with the several-screens rows View grew taller than
            // the room under the bar at 900 points, so egui opened it at the word's side.
            let room = crate::kit::menu::room_under(ui.ctx(), rect, BAR_MENU_GAP);
            egui::Popup::menu(&resp)
                .style(menu_look)
                .align(egui::RectAlign::BOTTOM_START)
                .align_alternatives(&[])
                .gap(BAR_MENU_GAP)
                // r46:grooves — View turns to its *Panels ▸* page in place, and Edit (r51:window)
                // to its «Snap ›»: a click inside them does not close them (each of their rows
                // closes it as it runs).
                .close_behavior(if i == 3 || i == 1 {
                    egui::PopupCloseBehavior::CloseOnClickOutside
                } else {
                    egui::PopupCloseBehavior::CloseOnClick
                })
                .show(|ui| menu_body(app, ui, i, room, resp.clicked() || switched));
        }
    }
}

/// The ≡ key of the minimal form: every menu as a submenu.
fn menu_key(app: &mut CantusApp, ui: &mut Ui, r: Rect, s: &Style) {
    view_page_forget_when_closed(ui.ctx()); // r46:grooves
    let resp = ui.interact(r, Id::new("toolbar-menus-all"), Sense::click());
    let open = egui::Popup::is_id_open(ui.ctx(), egui::Popup::default_response_id(&resp));
    let st = State::of(&resp, false);
    with_brush(ui.painter(), |b| {
        p::well(b, r, s, None);
        p::tint(b, r, s, st, s.t.highlight, 0.2);
        let st = if open {
            State {
                hovered: true,
                ..st
            }
        } else {
            st
        };
        p::icon(b, r, s, Glyph::Menu, st, s.t.highlight, 20.0);
    });
    if resp.hovered() {
        crate::kit::hint::set_text(
            ui.ctx(),
            &t("topbar.menus_all"),
            "",
            crate::kit::hint::Caps {
                menu: true,
                ..crate::kit::hint::Caps::NONE
            },
        );
    }
    if open || resp.clicked() {
        egui::Popup::menu(&resp).style(menu_look).show_fit(|ui| {
            let room =
                (ui.ctx().content_rect().height() - 2.0 * crate::kit::menu::FIT_MARGIN).max(80.0);
            for (i, key) in MENUS.iter().enumerate() {
                // r46:grooves (review C3) — View turns to its *Panels ▸* page in place here
                // too: a click inside it does not close the tree (each row closes it as it
                // runs), as on the bar.
                let mut config = egui::containers::menu::MenuConfig::find(ui);
                if i == 3 || i == 1 {
                    // r51:window — and Edit's «Snap ›».
                    config = config.close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside);
                }
                egui::containers::menu::SubMenuButton::new(t(key))
                    .config(config)
                    .ui(ui, |ui| menu_body(app, ui, i, room, false));
            }
        });
    }
}

/// One of the bar's menus, kept inside the window: one taller than it scrolls (the owner,
/// 2026-11-11: View ran off the foot of a 1080-px screen with nothing to scroll).
/// `room`: what its whole sheet may take (under its word, for the bar's); `opening`: the
/// frame it opens, from its head.
fn menu_body(app: &mut CantusApp, ui: &mut Ui, i: usize, room: f32, opening: bool) {
    crate::kit::menu::fit_in(ui, room, opening, |ui| match i {
        0 => file_menu(app, ui),
        1 => edit_menu(app, ui, opening), // r51:window — a fresh Edit opens on its first page
        2 => clip_menu(app, ui),
        3 => view_menu(app, ui, opening), // r46:grooves — a fresh menu opens on its first page
        4 => options_menu(app, ui),
        _ => help_menu(app, ui),
    });
}

/// The menus' look (ADR 0024 §4, FL 2026): the kit's menu face, 22-pt rows, the hover
/// in the menu's own colour, text in the body role.
pub(super) fn menu_look(style: &mut egui::Style) {
    egui::containers::menu::menu_style(style);
    let s = Style::current();
    let t = s.t;
    let v = &mut style.visuals;
    v.window_fill = t.menu;
    v.panel_fill = t.menu;
    v.window_stroke = egui::Stroke::new(1.0, shade(t.menu, -0.22));
    v.menu_corner_radius = egui::CornerRadius::same(s.r(4.0).round() as u8);
    v.override_text_color = Some(t.menu_text);
    v.weak_text_color = Some(with_alpha(t.menu_text, 0.72));
    for w in [&mut v.widgets.inactive, &mut v.widgets.noninteractive] {
        w.weak_bg_fill = egui::Color32::TRANSPARENT;
        w.bg_fill = shade(t.menu, -0.06);
        w.fg_stroke.color = t.menu_text;
        w.bg_stroke = egui::Stroke::new(1.0, shade(t.menu, -0.16));
    }
    for w in [
        &mut v.widgets.hovered,
        &mut v.widgets.active,
        &mut v.widgets.open,
    ] {
        w.weak_bg_fill = t.menu_hover;
        w.bg_fill = t.menu_hover;
        w.fg_stroke.color = t.menu_text_hover;
        w.bg_stroke = egui::Stroke::NONE;
    }
    style.spacing.button_padding = Vec2::new(10.0, 3.0);
    style.spacing.interact_size.y = 22.0;
    style.spacing.menu_margin = egui::Margin::same(4);
    style.override_font_id = Some(Role::Body.font(s.tk()));
}
/// What a row of one of the bar's menus does.
#[derive(Clone)]
enum Do {
    Run(crate::keymap::Action),
    Command(crate::menu_commands::MenuCommand),
    Undo,
    Redo,
    Shortcuts,
    About,
    ExportVideo,
    Pane(Pane),
    TempoLane,
    /// Several screens (ADR 0148 §7): a row of the layouts (built-ins among them), and the
    /// windows' rescue rows.
    LayoutRow(crate::windows_layouts::LayoutRow),
    GatherWindows,
    DockEveryWindow,
    Appearance,
    Settings,
    Customise,
    KeyboardPiano,
    Stats,
    /// r46:grooves — the View menu's *Panels ▸* page, and back from it.
    PanelsPage, // r46:grooves
    MainPage, // r46:grooves
    /// r51:w-editors — the Edit menu's magnet and follow rows: the arrangement's snap and
    /// its following the playhead, toggled.
    ToggleSnap,
    ToggleFollow,
    /// r51:window — the Edit menu's «Snap ›» page (board W15, FL's Snap menu): the switch,
    /// the toolbar's grid list (`arrangement::tools::grid_rows`) and «No snap».
    SnapPage,
    Grid(crate::views::arrangement::tools::GridPick),
    SnapOff,
    Band,
    Separator,
}

/// One row of a bar menu: its words, its check, the action whose key it shows, whether it
/// can be chosen now, and what it does.
struct Row {
    words: Words,
    check: crate::kit::menu::Check,
    key: Option<crate::keymap::Action>,
    enabled: bool,
    what: Do,
}

/// A row's words: a string key, or text made now (an undo's name, a layout's name).
enum Words {
    Key(&'static str),
    Text(String),
}

impl Row {
    fn new(words: &'static str, what: Do) -> Row {
        Row {
            words: Words::Key(words),
            check: crate::kit::menu::Check::None,
            key: match what {
                Do::Run(a) => Some(a),
                _ => None,
            },
            enabled: true,
            what,
        }
    }
    fn run(action: crate::keymap::Action, words: &'static str) -> Row {
        Row::new(words, Do::Run(action))
    }
    fn command(c: crate::menu_commands::MenuCommand) -> Row {
        Row::new(c.key(), Do::Command(c))
    }
    fn separator() -> Row {
        Row::new("", Do::Separator)
    }
    fn band(words: Words) -> Row {
        Row {
            words,
            ..Row::new("", Do::Band)
        }
    }
    fn checked(mut self, on: bool) -> Row {
        self.check = if on {
            crate::kit::menu::Check::On
        } else {
            crate::kit::menu::Check::Off
        };
        self
    }
    fn key(mut self, action: crate::keymap::Action) -> Row {
        self.key = Some(action);
        self
    }
    /// r51 — the app's own icon in the check column (board 12, `kit::menu::Check::Icon`).
    fn icon(mut self, name: &'static str) -> Row {
        self.check = crate::kit::menu::Check::Icon(name);
        self
    }
    /// r51:window — a switch wearing its icon, lit when `on` (board W15's magnet and follow).
    fn lit(mut self, name: &'static str, on: bool) -> Row {
        self.check = crate::kit::menu::Check::Lit(name, on);
        self
    }
    /// r51 — an action that deletes: the eraser and the destructive red
    /// (`kit::menu::Check::Danger`).
    fn danger(mut self) -> Row {
        self.check = crate::kit::menu::Check::Danger;
        self
    }
    fn enabled(mut self, on: bool) -> Row {
        self.enabled = on;
        self
    }
    fn text(mut self, words: String) -> Row {
        self.words = Words::Text(words);
        self
    }
}

/// A bar menu's rows as one kit menu (round 39's light rows, one frame, each action's key
/// on the right) — every bar menu alike. They were egui's own buttons and check boxes and a
/// kit menu per row: rows of two heights and boxed entries, until the owner's screen showed
/// them (2026-11-11). A click closes the menu and does what the row says.
fn bar_menu(app: &mut CantusApp, ui: &mut Ui, rows: &[Row]) {
    bar_menu_at(app, ui, rows, 240.0);
}

/// [`bar_menu`] at least `width` wide (a second list under the first, as wide as it).
fn bar_menu_at(app: &mut CantusApp, ui: &mut Ui, rows: &[Row], width: f32) {
    let Some(what) = bar_list(app, ui, rows, width) else {
        return;
    };
    ui.close();
    let ctx = ui.ctx().clone();
    run_row(app, &ctx, what);
}

/// [`bar_menu`]'s list alone: the row chosen, if one was.
fn bar_list(app: &CantusApp, ui: &mut Ui, rows: &[Row], width: f32) -> Option<Do> {
    use crate::kit::menu::Item;
    use crate::kit::text::Src;
    let keys: Vec<Option<String>> = rows
        .iter()
        .map(|r| {
            r.key
                .and_then(|a| app.keymap.bindings_for(a).first().map(|b| b.display()))
        })
        .collect();
    let items: Vec<Item<'_>> = rows
        .iter()
        .zip(&keys)
        .map(|(r, k)| {
            let label = match &r.words {
                Words::Key(key) => Src::Key(key),
                Words::Text(text) => Src::Str(text),
            };
            match r.what {
                Do::Band => Item::Band(label),
                Do::Separator => Item::Separator,
                _ => Item::Action {
                    label,
                    check: r.check,
                    shortcut: k.as_deref(),
                    submenu: matches!(r.what, Do::PanelsPage | Do::SnapPage), // r46:grooves, r51:window
                    enabled: r.enabled,
                },
            }
        })
        .collect();
    let clicked = crate::kit::widgets::menu_list(ui, &items, width)
        .1
        .clicked?;
    let row = &rows[clicked];
    row.enabled.then(|| row.what.clone())
}

fn run_row(app: &mut CantusApp, ctx: &egui::Context, what: Do) {
    match what {
        // r51:w-editors
        Do::ToggleSnap => app.arrangement.snap = !app.arrangement.snap,
        Do::ToggleFollow => app.arrangement.follow = !app.arrangement.follow,
        Do::Grid(pick) => crate::views::arrangement::tools::pick_grid(&mut app.arrangement, pick),
        Do::SnapOff => app.arrangement.snap = false,
        Do::SnapPage => {}

        Do::Run(a) => app.run_action(a),
        Do::Command(c) => c.run(app, ctx),
        Do::Undo => app.undo(),
        Do::Redo => app.redo(),
        Do::Shortcuts => app.show_shortcuts = true,
        Do::About => app.show_about = true,
        Do::ExportVideo => crate::video_export::open(app),
        Do::Pane(pane) => app.toggle_pane(pane),
        Do::TempoLane => app.toggle_tempo_lane(),
        Do::LayoutRow(row) => app.apply_layout_row(&row),
        Do::GatherWindows => app.gather_windows(),
        Do::DockEveryWindow => app.dock_every_window(),
        Do::Appearance => app.show_theme_editor = true,
        Do::Settings => app.show_settings = true,
        Do::Customise => super::more::open_customise(app),
        Do::KeyboardPiano => app.keyboard_piano = !app.keyboard_piano,
        Do::Stats => app.show_stats = !app.show_stats,
        Do::PanelsPage | Do::MainPage => {} // r46:grooves — the View menu turns its page
        Do::Band | Do::Separator => {}
    }
}

fn file_menu(app: &mut CantusApp, ui: &mut Ui) {
    use crate::keymap::Action;
    use crate::menu_commands::MenuCommand as M;
    // r39:ux-b — every row that is an action shows its key (ADR 0110); the rest run the
    // commands the palette offers under the same words.
    let rows = [
        Row::run(Action::NewProject, "menu.new"),
        // Round 31 (ADR 0072): the start page, with its templates and the recent projects.
        Row::run(Action::NewFromTemplate, "action.new-from-template"),
        Row::run(Action::DemoSongs, "demos.menu"),
        Row::run(Action::Open, "menu.open"),
        Row::separator(),
        Row::run(Action::Save, "menu.save"),
        Row::run(Action::SaveAs, "menu.save_as"),
        Row::run(Action::SaveAsTemplate, "action.save-as-template"),
        Row::run(Action::SaveTrackTemplate, "action.save-track-template"),
        // Audio (ADR 0025): every file of the project into its folder.
        Row::command(M::CollectAndSave),
        Row::separator(),
        Row::command(M::ImportAudio),
        // r35:import — for the selected dancer; with none, the status says what to do.
        Row::command(M::ImportCharacter),
        Row::run(Action::ExportWav, "menu.export_wav"),
        // r35:video
        Row::new("video.menu", Do::ExportVideo),
        // Round 17: MIDI, stems (ADR 0033) and DAWproject.
        Row::separator(),
        Row::command(M::ImportMidi),
        Row::command(M::ExportMidi),
        Row::command(M::ExportStems).enabled(!app.export.busy()),
        Row::separator(),
        Row::command(M::ImportMusicXml),
        Row::command(M::ImportDawProject),
        Row::command(M::ExportDawProject),
        Row::separator(),
        Row::command(M::Quit),
    ];
    bar_menu(app, ui, &rows);
}

/// The Edit menu, on its first page or on «Snap ›» (r51:window, board W15): the page turns
/// in place, as the View menu's *Panels ▸* does.
fn edit_menu(app: &mut CantusApp, ui: &mut Ui, opening: bool) {
    let page = Id::new(EDIT_PAGE);
    if opening {
        ui.ctx().data_mut(|d| d.remove_temp::<bool>(page));
    }
    let pass = ui.ctx().cumulative_pass_nr();
    ui.ctx()
        .data_mut(|d| d.insert_temp(Id::new(EDIT_SEEN), pass));
    let snap = ui.ctx().data(|d| d.get_temp::<bool>(page)).unwrap_or(false);
    let rows = if snap { snap_rows(app) } else { edit_rows(app) };
    let Some(what) = bar_list(app, ui, &rows, 240.0) else {
        return;
    };
    let ctx = ui.ctx().clone();
    match what {
        Do::SnapPage => {
            ctx.data_mut(|d| d.insert_temp(page, true));
        }
        Do::MainPage => {
            ctx.data_mut(|d| d.remove_temp::<bool>(page));
        }
        other => {
            ctx.data_mut(|d| d.remove_temp::<bool>(page));
            ui.close();
            run_row(app, &ctx, other);
        }
    }
}

/// r51:window — the temporary memory that the Edit menu shows its «Snap ›» page, and the
/// pass it was last drawn in.
const EDIT_PAGE: &str = "edit-menu-snap";
const EDIT_SEEN: &str = "edit-menu-seen";

/// r51:window — the Edit menu's «Snap ›» page (board W15; FL's Snap menu lists the grid):
/// the way back, the magnet's switch as the first page has it, the toolbar's grid list
/// (one source, `arrangement::tools::grid_rows`, so a choice in either shows in both), and
/// «No snap», the toolbar field's word for the magnet off.
fn snap_rows(app: &CantusApp) -> Vec<Row> {
    use crate::keymap::Action;
    let v = &app.arrangement;
    let mut rows = vec![
        Row::new("arrange.menu.back", Do::MainPage),
        Row::separator(),
        Row::new("menu51.snap", Do::ToggleSnap)
            .lit("snap", v.snap)
            .key(Action::ToggleSnap),
        Row::separator(),
    ];
    for g in crate::views::arrangement::tools::grid_rows(v.grid, v.grid_auto) {
        let Some(pick) = g.pick else {
            rows.push(Row::separator());
            continue;
        };
        let mut row = Row::new(g.label, Do::Grid(pick));
        row.check = g.check;
        if g.triplets {
            row = row.key(Action::GridTriplets);
        }
        rows.push(row);
    }
    rows.push(Row::separator());
    let mut off = Row::new("arrange.grid.off", Do::SnapOff);
    off.check = crate::kit::menu::Check::Radio(!v.snap);
    rows.push(off);
    rows
}

/// r51:w-editors — the Edit menu as the board W15 (`menu51.py`, `menus-A-*`) orders it: Undo
/// and Redo first, the clipboard, «Select» and its rows under a section title, the magnet
/// and following the playhead, the edits that remain, and the destructive Delete last, after
/// a separator. The icons, the danger ink and the section title are the kit painter's
/// (`kit::menu`: `Check::Icon`, `Check::Danger`, `Item::Band`). The magnet and following wear
/// their icons as the board draws them, lit in the focus colour while on (`Check::Lit`), so
/// whether they are on still reads.
fn edit_rows(app: &CantusApp) -> Vec<Row> {
    use crate::keymap::Action;
    let undo = app.bus.undo_label_key();
    let redo = app.bus.redo_label_key();
    // Through `run_action`, not straight to the note methods: these mean one thing in the
    // piano roll and another in the arrangement (ADR 0010).
    vec![
        Row::new("menu.undo", Do::Undo)
            .text(undo.map_or_else(
                || t("menu.undo"),
                |k| tf("menu.undo_named", &[("what", &t(k))]),
            ))
            .key(Action::Undo)
            .icon("undo")
            .enabled(undo.is_some()),
        Row::new("menu.redo", Do::Redo)
            .text(redo.map_or_else(
                || t("menu.redo"),
                |k| tf("menu.redo_named", &[("what", &t(k))]),
            ))
            .key(Action::Redo)
            .icon("redo")
            .enabled(redo.is_some()),
        Row::separator(),
        Row::run(Action::Cut, "menu.cut").icon("slice"),
        Row::run(Action::Copy, "menu.copy"),
        Row::run(Action::Paste, "menu.paste"),
        Row::run(Action::Duplicate, "menu.duplicate"),
        Row::separator(),
        // «Select», the section's title (the painter draws a band as the board's title).
        Row::band(Words::Key("menu51.select")),
        Row::run(Action::SelectAll, "menu51.select_all").icon("select"),
        Row::run(Action::SelectSameColor, "menu51.select_same_color")
            .enabled(app.can_select_same_color()),
        Row::run(Action::InvertSelection, "menu51.select_invert"),
        Row::run(Action::SelectLinked, "menu51.select_linked"),
        Row::run(Action::ClearSelection, "menu51.select_none"),
        Row::separator(),
        // r51:window — «Snap ›»: the board's submenu, the switch and the grid on its page.
        Row::new("menu51.snap", Do::SnapPage).lit("snap", app.arrangement.snap),
        Row::new("menu51.follow", Do::ToggleFollow)
            .lit("follow", app.arrangement.follow)
            .key(Action::ToggleFollow),
        Row::separator(),
        Row::run(Action::Quantize, "menu.quantize"),
        // The selected strip's route menu (round 25).
        Row::run(Action::RouteMenu, "routing.menu.route_menu"),
        Row::separator(),
        Row::run(Action::Delete, "menu.delete").danger(),
    ]
}

/// r51:w-editors — the Edit menu's rows by their words, in order (the tests read it).
pub fn edit_menu_keys(app: &CantusApp) -> Vec<String> {
    edit_rows(app)
        .into_iter()
        .filter(|r| !matches!(r.what, Do::Separator))
        .map(|r| match (r.what, r.words) {
            (Do::Undo, _) => "menu.undo".to_string(),
            (Do::Redo, _) => "menu.redo".to_string(),
            (_, Words::Key(k)) => k.to_string(),
            (_, Words::Text(t)) => t,
        })
        .collect()
}

/// r51:window — the Edit menu's rows the keys walk (enabled, not a title or a line), by their
/// words, in order: the arrows count over these (`menu_keys`).
pub fn edit_menu_walked(app: &CantusApp) -> Vec<String> {
    edit_rows(app)
        .into_iter()
        .filter(|r| r.enabled && !matches!(r.what, Do::Separator | Do::Band))
        .map(|r| match (r.what, r.words) {
            (Do::Undo, _) => "menu.undo".to_string(),
            (Do::Redo, _) => "menu.redo".to_string(),
            (_, Words::Key(k)) => k.to_string(),
            (_, Words::Text(t)) => t,
        })
        .collect()
}

/// The area a View menu key shows or hides (what its check says), for a controller's
/// light (round 29, review 3 of ADR 0062, #48).
pub fn pane_of(action: crate::keymap::Action) -> Option<Pane> {
    use crate::keymap::Action;
    Some(match action {
        Action::ViewArrangement => Pane::Arrangement,
        Action::ViewChannelRack => Pane::ChannelRack,
        Action::ViewPianoRoll => Pane::PianoRoll,
        Action::ViewMixer => Pane::Mixer,
        Action::ToggleBrowser => Pane::Browser,
        Action::ViewRouting => Pane::Routing,
        Action::ViewControllers => Pane::Controllers,
        Action::ViewHistory => Pane::History,
        Action::ViewScore => Pane::Score,
        Action::ToggleSessionView => Pane::Session, // r33:launcher
        Action::ToggleInspector => Pane::Inspector,
        // The clips list, which the View menu checks too (review 4, #26).
        Action::ToggleClips => Pane::Clips,
        _ => return None,
    })
}

/// The **View** menu: every area with its check and its key, the tempo track, the stage, the
/// devices and the clip browser, the layouts in a band of their own (no submenu), the
/// interface's zoom, and the settings.
fn view_menu(app: &mut CantusApp, ui: &mut Ui, opening: bool) {
    // r46:grooves — two pages in one place (the kit's submenu, as the track menu's): the
    // main one, and *Panels ▸* with the areas beyond the main ones and the browsers.
    let page = Id::new(VIEW_PAGE);
    if opening {
        ui.ctx().data_mut(|d| d.remove_temp::<bool>(page));
    }
    // Shown this pass: the page is kept while the menu stays open (from any place).
    let pass = ui.ctx().cumulative_pass_nr();
    ui.ctx()
        .data_mut(|d| d.insert_temp(Id::new(VIEW_SEEN), pass));
    let panels = ui.ctx().data(|d| d.get_temp::<bool>(page)).unwrap_or(false);
    let rows = if panels {
        panel_rows(app)
    } else {
        view_rows(app)
    };
    let Some(what) = bar_list(app, ui, &rows, 240.0) else {
        return;
    };
    let ctx = ui.ctx().clone();
    match what {
        Do::PanelsPage => {
            ctx.data_mut(|d| d.insert_temp(page, true));
        }
        Do::MainPage => {
            ctx.data_mut(|d| d.remove_temp::<bool>(page));
        }
        other => {
            ctx.data_mut(|d| d.remove_temp::<bool>(page));
            ui.close();
            run_row(app, &ctx, other);
        }
    }
}

/// r46:grooves — the temporary memory that the View menu shows its *Panels ▸* page, and the
/// pass it was last drawn in.
const VIEW_PAGE: &str = "view-menu-panels";
const VIEW_SEEN: &str = "view-menu-seen";

/// r46:grooves (review C3) — once a frame, wherever the top bar is drawn: a View menu not
/// drawn last pass was closed (from the bar, the ≡ key or the keyboard), so it opens again
/// on its first page.
fn view_page_forget_when_closed(ctx: &egui::Context) {
    let pass = ctx.cumulative_pass_nr();
    // r51:window — the Edit menu's «Snap ›» page the same way.
    for (page, seen) in [(VIEW_PAGE, VIEW_SEEN), (EDIT_PAGE, EDIT_SEEN)] {
        let last = ctx.data(|d| d.get_temp::<u64>(Id::new(seen)));
        if last.is_some_and(|s| s + 1 < pass) {
            ctx.data_mut(|d| {
                d.remove_temp::<bool>(Id::new(page));
                d.remove_temp::<u64>(Id::new(seen));
            });
        }
    }
}

/// r46:grooves — the View menu's *Panels ▸* page: the way back, then the areas past the main
/// ones (each with its key) and the browsers (devices, clips, grooves).
fn panel_rows(app: &CantusApp) -> Vec<Row> {
    let mut rows = vec![
        Row::new("arrange.menu.back", Do::MainPage),
        Row::separator(),
    ];
    for (i, pane) in PANELS_PAGE.into_iter().enumerate() {
        if i == PANELS_AREAS {
            rows.push(Row::separator());
        }
        if i < PANELS_AREAS {
            rows.push(area_row(app, pane));
        } else {
            rows.push(
                Row::new(panel_label_key(pane), Do::Pane(pane)).checked(app.pane_shown(pane)),
            );
        }
    }
    rows
}

/// r46:grooves — the View menu's *Panels ▸* page, in its order: the areas past the main
/// ones (each with its key), then the browsers — the devices panel (round 20), the clip
/// browser (round 26), the grooves (round 46). The window's menu and the Mac's bar
/// (`macos::menu`) both read it.
pub const PANELS_PAGE: [Pane; 7] = [
    Pane::Routing,
    Pane::Controllers,
    Pane::Score,
    Pane::Session,
    Pane::Devices,
    Pane::Clips,
    Pane::Grooves,
];

/// r46:grooves — how many of [`PANELS_PAGE`] are areas (a separator follows them).
pub const PANELS_AREAS: usize = 4;

/// r46:grooves — the words of a row of the *Panels ▸* page.
pub fn panel_label_key(pane: Pane) -> &'static str {
    match pane {
        Pane::Devices => "picker.menu.view_devices",
        Pane::Clips => "action.toggle-clips",
        Pane::Grooves => "grooves.title",
        p => p.title_key(),
    }
}

/// One area's row of the View menu: its name, its check, its key.
fn area_row(app: &CantusApp, pane: Pane) -> Row {
    use crate::keymap::Action;
    let action = match pane {
        Pane::Arrangement => Action::ViewArrangement,
        Pane::ChannelRack => Action::ViewChannelRack,
        Pane::PianoRoll => Action::ViewPianoRoll,
        Pane::Mixer => Action::ViewMixer,
        Pane::Browser => Action::ToggleBrowser,
        Pane::Routing => Action::ViewRouting,
        Pane::Controllers => Action::ViewControllers,
        Pane::History => Action::ViewHistory,
        Pane::Score => Action::ViewScore,
        Pane::Session => Action::ToggleSessionView,
        _ => Action::ToggleInspector,
    };
    Row::new(pane.title_key(), Do::Pane(pane))
        .checked(app.pane_shown(pane))
        .key(action)
}

/// The View menu's rows that carry a tick, by their words' key, and whether each is ticked
/// now (tests: the tick says what the user sees).
pub fn view_menu_ticks(app: &CantusApp) -> Vec<(&'static str, bool)> {
    use crate::kit::menu::Check;
    view_rows(app)
        .into_iter()
        .chain(panel_rows(app)) // r46:grooves — both pages
        .filter_map(|r| match (r.words, r.check) {
            (Words::Key(k), Check::On) => Some((k, true)),
            (Words::Key(k), Check::Off) => Some((k, false)),
            _ => None,
        })
        .collect()
}

/// The View menu's rows as they stand now.
fn view_rows(app: &CantusApp) -> Vec<Row> {
    use crate::keymap::Action;
    use crate::menu_commands::MenuCommand as M;
    let mut rows: Vec<Row> = Vec::new();
    // Every area, with its key: the same toggles as the toolbar's window keys, the Routing
    // tab after the mixer (round 25), the controller mappings (round 29, ADR 0062), the undo
    // history (round 31, ADR 0072), the score (round 32, ADR 0075), the session view
    // (round 33).
    // r46:grooves — the main areas and the history here; the rest on *Panels ▸* (the menu
    // fits a 900-pt window whole: `menus_in_window`).
    let areas = std::iter::once(Pane::Browser)
        .chain(Pane::ZONES)
        .chain([Pane::History]);
    for pane in areas {
        rows.push(area_row(app, pane));
    }
    rows.push(Row::new("menu.view_panels", Do::PanelsPage)); // r46:grooves
                                                             // The arrangement's tempo track (round 29, ADR 0060).
    rows.push(
        Row::new("tempo.view_menu", Do::TempoLane)
            .checked(app.tempo_lane_shown())
            .key(Action::ToggleTempoTrack),
    );
    // The stage, its companion window and streaming (round 35): ticked when a dancer is on
    // screen — not merely the switch (round 40: a dancer its own Hide hid left it ticked).
    rows.push(
        Row::run(Action::ToggleStage, "stage.view.stage")
            .checked(crate::stage::show::on_screen(app)),
    );
    let stage = &app.settings.stage;
    rows.push(
        Row::run(Action::ToggleCompanion, "stage.view.companion").checked(stage.companion_open),
    );
    rows.push(Row::run(Action::ToggleStreaming, "stage.view.streaming").checked(stage.streaming));
    // The full device picker and the command palette (round 31, ADR 0072); the devices
    // panel and the clip browser are on *Panels ▸* (r46:grooves).
    rows.push(Row::command(M::DevicePicker));
    rows.push(Row::run(Action::CommandPalette, "action.command-palette"));
    // The layouts (round 30): the saved ones to choose, then save, delete and reset.
    rows.push(Row::separator());
    rows.push(Row::band(Words::Key("menu.layout")));
    // Several screens (ADR 0148 §7): Default, the built-in layouts (dimmed where the screens
    // are too few), the user's — the first nine on Alt+1 … Alt+9.
    let current = app.layouts.current.name.clone();
    let keys = [
        Action::Layout1,
        Action::Layout2,
        Action::Layout3,
        Action::Layout4,
        Action::Layout5,
        Action::Layout6,
        Action::Layout7,
        Action::Layout8,
        Action::Layout9,
    ];
    for (n, lr) in app.layout_rows().into_iter().enumerate() {
        use crate::windows_layouts::LayoutRow as L;
        let (words, name) = match &lr {
            L::Default => (
                crate::i18n::t("layout.default"),
                crate::layout::DEFAULT_NAME.to_string(),
            ),
            L::Builtin(b) => (crate::i18n::t(b.label_key()), b.name().to_string()),
            L::Saved(n) => (n.clone(), n.clone()),
        };
        let fits = app.layout_row_fits(&lr);
        let mut row = Row::new("", Do::LayoutRow(lr)).text(words).enabled(fits);
        row.check = crate::kit::menu::Check::Radio(name == current);
        if let Some(a) = keys.get(n) {
            row = row.key(*a);
        }
        rows.push(row);
    }
    let is_saved = app.layouts.saved.iter().any(|l| l.name == current);
    rows.push(Row::command(M::SaveLayoutAs));
    rows.push(Row::command(M::DeleteLayout).enabled(is_saved));
    rows.push(Row::command(M::ResetLayout));
    // Several screens (ADR 0148 §§2, 8, 9): a window of its own, the screens map, and the
    // rescue once a window is open (F11's full screen is the palette's and its key's).
    rows.push(Row::run(Action::MoveToNewWindow, "screens.view.new_window"));
    if !app.windows.is_empty() {
        rows.push(Row::new("screens.view.gather", Do::GatherWindows));
        rows.push(Row::new("screens.view.dock_all", Do::DockEveryWindow));
    }
    rows.push(Row::run(Action::ShowScreens, "screens.view.map"));
    rows.push(Row::separator());
    for (action, key) in [
        (Action::ZoomIn, "workspace.zoom_in"),
        (Action::ZoomOut, "workspace.zoom_out"),
        (Action::ZoomReset, "workspace.zoom_reset"),
        (Action::PickElement, "theme.inspect"),
        (Action::CloseFloating, "workspace.close_floating"),
    ] {
        rows.push(Row::run(action, key));
    }
    rows.push(Row::separator());
    rows.push(Row::new("settings.appearance", Do::Appearance));
    // r51:theme — the tracks in the shown theme's colours (ADR 0201).
    rows.push(Row::command(M::RecolourTracks).enabled(app.can_recolour_tracks()));
    rows.push(Row::new("menu.settings", Do::Settings));
    // Round 28 (ADR 0052): which groups the top bar shows, and in what order.
    rows.push(Row::new("topbar.customise", Do::Customise));
    rows.push(Row::new("menu.keyboard_piano", Do::KeyboardPiano).checked(app.keyboard_piano));
    rows.push(Row::new("menu.stats", Do::Stats).checked(app.show_stats));
    rows
}

/// Open the top bar's menu `i` (0 File … 4 Options, 5 Help) — the screenshots.
pub fn open_menu(ctx: &egui::Context, i: usize) {
    egui::Popup::open_id(ctx, Id::new(("toolbar-menu", i)).with("popup"));
}

/// FL's *Options* (round 30): the entries of the menu model the Mac's bar shows too
/// (`crate::macos::menu::options`), so the two never differ.
fn options_menu(app: &mut CantusApp, ui: &mut Ui) {
    use crate::kit::menu::{Check, Item};
    use crate::kit::text::Src;
    use crate::macos::menu::{self as model, Entry, Pick};
    let menu = model::options(&app.keymap);
    // One kit menu, as the editors' (FL's light rows), each action's key at the right.
    let keys: Vec<Option<String>> = menu
        .entries
        .iter()
        .map(|e| match e {
            Entry::Item {
                pick: Pick::Action(a),
                ..
            } => app.keymap.bindings_for(*a).first().map(|b| b.display()),
            _ => None,
        })
        .collect();
    let items: Vec<Item<'_>> = menu
        .entries
        .iter()
        .zip(&keys)
        .map(|(e, k)| match e {
            Entry::Item { label, .. } | Entry::System { label, .. } => Item::Action {
                label: Src::Str(label),
                check: Check::None,
                shortcut: k.as_deref(),
                submenu: false,
                enabled: true,
            },
            Entry::Separator => Item::Separator,
            // r46:grooves — the model's submenus (the Mac's View ▸ Panels ▸); Options has none.
            Entry::Submenu { label, .. } => Item::Action {
                label: Src::Str(label),
                check: Check::None,
                shortcut: None,
                submenu: true,
                enabled: false,
            },
        })
        .collect();
    let clicked = crate::kit::widgets::menu_list(ui, &items, 230.0).1.clicked;
    if let Some(Entry::Item { pick, .. }) = clicked.map(|i| &menu.entries[i]) {
        let pick = *pick;
        ui.close();
        let ctx = ui.ctx().clone();
        model::run(app, &ctx, pick);
    }
}

fn help_menu(app: &mut CantusApp, ui: &mut Ui) {
    // The manual (the copy installed beside the program, in the interface's language),
    // the release notes and GitHub's forms for a bug or an idea (round 22).
    use crate::menu_commands::MenuCommand as M;
    let rows = [
        Row::command(M::Manual),
        Row::command(M::ReleaseNotes),
        Row::new("menu.shortcuts", Do::Shortcuts),
        Row::separator(),
        Row::command(M::ReportBug),
        Row::command(M::SuggestFeature),
        Row::separator(),
        Row::command(M::CheckForUpdates),
        Row::new("menu.about", Do::About),
        // About, scrolled to the credits: the Bible translations and every sound pack
        // (round 26).
        Row::command(M::Credits),
    ];
    bar_menu(app, ui, &rows);
}

/// The **Clip** menu: everything goes through `run_action`, and every entry shows the key
/// bound to it, so the menu teaches the shortcut instead of replacing it. Two kit lists
/// round the clip colours' swatches.
fn clip_menu(app: &mut CantusApp, ui: &mut Ui) {
    use crate::keymap::Action;
    use crate::menu_commands::MenuCommand as M;
    // FL's Tools ▸ Last tweaked ▸ Create automation clip, here where clips are made
    // (ADR 0027): enabled once a parameter has been moved, and saying which; FL's *Link to
    // controller* for the same parameter (round 29, review 1 of ADR 0062).
    let tweaked = app
        .automation
        .last_tweaked
        .clone()
        .map(|t| crate::automation::target_name(app.project(), &t));
    let selection = app.clip_selection();
    let any = !selection.is_empty();
    let (muted, looping) = selection
        .first()
        .and_then(|(t, c)| app.project().track(*t)?.clip(*c))
        .map(|c| (c.muted, c.content_length.is_some()))
        .unwrap_or((false, false));
    let mut rows = vec![
        Row::run(Action::AutomateLastTweaked, "auto.menu.last_tweaked").enabled(tweaked.is_some()),
        Row::run(Action::LinkLastTweaked, "action.link-last-tweaked").enabled(tweaked.is_some()),
    ];
    if let Some(name) = tweaked {
        rows.push(Row::band(Words::Text(name)));
    }
    rows.push(Row::separator());
    // The whole menu is about the clip selection; with none there is nothing to enable.
    for (action, key) in [
        (Action::SplitClip, "clip.split"),
        (Action::GlueClips, "clip.glue"),
        (Action::Duplicate, "clip.duplicate"),
        // Linked clips (ADR 0037).
        (Action::MakeUnique, "clip.make_unique"),
        (Action::LinkClips, "action.link-clips"),
        (Action::SelectLinked, "clip.select_linked"),
        (Action::LinkTo, "clip.link_to"),
    ] {
        rows.push(Row::run(action, key).enabled(any));
    }
    rows.push(Row::separator());
    let mute_key = if muted { "clip.unmute" } else { "clip.mute" };
    rows.push(Row::run(Action::ToggleClipMute, mute_key).enabled(any));
    let loop_key = if looping {
        "clip.loop_off"
    } else {
        "clip.loop_on"
    };
    rows.push(Row::run(Action::ToggleClipLoop, loop_key).enabled(any));
    rows.push(Row::separator());
    bar_menu(app, ui, &rows);
    let width = ui.min_rect().width();
    // The clip's colour: the swatches, then the track's own.
    ui.add_enabled_ui(any, |ui| {
        let name = t("clip.color");
        // r51:theme — the theme's own eight in a row of their own, over the palette's.
        for colours in app.colour_swatches() {
            ui.horizontal(|ui| {
                for c in colours {
                    let col = crate::theme::track_color(c);
                    let size = Vec2::splat(16.0);
                    let r = views::workspace_widgets::swatch(ui, col, size, false, &name);
                    if r.clicked() {
                        app.set_clip_color(Some(c));
                        ui.close();
                    }
                }
            });
        }
    });
    let rows = [
        Row::command(M::ClipTrackColour).enabled(any),
        Row::separator(),
        Row::command(M::DeleteClips).enabled(any),
    ];
    bar_menu_at(app, ui, &rows, width);
}

/// What a summary line was made from: the tracks, the strips, the song's end.
/// r42:tuning-face — and the song's tuning (`tuning::words::summary_key`): it is in the line.
type SummaryKey = Option<(usize, usize, i64, u64, crate::i18n::Locale)>;

thread_local! {
    /// The summary line and what it was made from: made again only when that changes (no
    /// allocation a frame).
    static SUMMARY: RefCell<(SummaryKey, String, usize)> =
        const { RefCell::new((None, String::new(), 0)) };
}

/// The song in a line under its name: its tracks, its bars and its
/// length. // r37:finish
#[cfg(test)]
pub fn summary(app: &CantusApp) -> String {
    summary_parts(app).0
}

/// [`summary`] and the length of the song's own line in it (where the tuning's part, when
/// there is one, begins).
pub fn summary_parts(app: &CantusApp) -> (String, usize) {
    let p = app.project();
    let end = p.content_end();
    let bar = views::bars::bar_len(p, cantus_core::Ticks(0)).0.max(1);
    let bars = (end.0 + bar - 1) / bar;
    let secs = views::bars::seconds_between(p, cantus_core::Ticks(0), end).max(0.0) as u64;
    use crate::i18n::tf_count;
    let line = crate::i18n::tf(
        "topbar.summary_line",
        &[
            (
                "tracks",
                &tf_count("topbar.summary.tracks", p.tracks.len(), &[]),
            ),
            (
                "bars",
                &tf_count("topbar.summary.bars", bars.max(0) as usize, &[]),
            ),
            ("time", &format!("{}:{:02}", secs / 60, secs % 60)),
        ],
    );
    // r42:tuning-face — only when the song is not in the default tuning (ADR 0155 §5).
    let base = line.len();
    match views::tuning::words::project_summary(p) {
        Some(tuning) => (format!("{line} \u{b7} {tuning}"), base),
        None => (line, base),
    }
}

#[cfg(test)]
mod summary_locale_tests {
    /// Round 44: the bar's summary follows the language at once, though nothing in the
    /// song changed (it was cached by the song's facts alone).
    #[test]
    fn the_summary_follows_the_language() {
        use crate::i18n::{set_thread_locale, Locale};
        let app = crate::app::CantusApp::from_parts(
            Some(crate::starter_project()),
            cantus_engine::EngineHandle::dummy(),
            false,
        );
        // This thread's language only: a test never writes the process's.
        set_thread_locale(Locale::En);
        let en = super::with_summary(&app, str::to_string);
        set_thread_locale(Locale::Es);
        let es = super::with_summary(&app, str::to_string);
        set_thread_locale(Locale::En);
        assert!(en.contains(" track"), "{en}");
        assert!(es.contains(" pista"), "{es}");
    }
}

#[cfg(test)]
mod summary_tests {
    /// r42 fix-ui (review ui#17): short of room, the tuning's parts go whole from the end —
    /// "· A415" first, then the temperament — never cut to "A4…"; the song's line stays.
    #[test]
    fn a_short_bar_drops_the_tunings_parts_whole() {
        let full = "4 tracks \u{b7} 4 bars \u{b7} 0:08 \u{b7} Werckmeister III in Eb \u{b7} A415";
        let base = "4 tracks \u{b7} 4 bars \u{b7} 0:08".len();
        let room = |n: usize| move |w: &str| w.chars().count() <= n;
        assert_eq!(super::fit_summary(full, base, room(200)), full);
        assert_eq!(
            super::fit_summary(full, base, room(55)),
            "4 tracks \u{b7} 4 bars \u{b7} 0:08 \u{b7} Werckmeister III in Eb"
        );
        assert_eq!(
            super::fit_summary(full, base, room(30)),
            "4 tracks \u{b7} 4 bars \u{b7} 0:08"
        );
        assert_eq!(
            super::fit_summary(full, base, room(5)),
            "4 tracks \u{b7} 4 bars \u{b7} 0:08"
        );
        assert_eq!(super::fit_summary("9 tracks", 8, room(3)), "9 tracks");
    }

    /// The song's summary line under its name: its tracks, bars and length (`dir-a`:
    /// "9 tracks · 64 bars · 2:03").
    #[test]
    fn the_summary_counts_the_song() {
        crate::i18n::set_thread_locale(crate::i18n::Locale::En);
        let mut app = crate::CantusApp::from_parts(
            Some(crate::starter_project()),
            cantus_engine::EngineHandle::dummy(),
            false,
        );
        let line = super::summary(&app);
        // One thing reads in the singular.
        assert_eq!(app.project().tracks.len(), 1);
        assert!(line.starts_with("1 track \u{b7} "), "{line}");
        app.add_track();
        let line = super::summary(&app);
        assert!(line.starts_with("2 tracks \u{b7} "), "{line}");
        assert!(
            line.contains(" bars \u{b7} ") && line.contains(':'),
            "{line}"
        );
    }

    /// r42:tuning-face — a song in a tuning of its own says it after its length, and only
    /// then (ADR 0155 §5).
    #[test]
    fn the_summary_names_the_tuning_only_when_it_is_not_the_default() {
        use cantus_core::tuning::{Temperament, Tuning, TuningSystem};
        crate::i18n::set_thread_locale(crate::i18n::Locale::En);
        let mut app = crate::CantusApp::from_parts(
            Some(crate::starter_project()),
            cantus_engine::EngineHandle::dummy(),
            false,
        );
        assert!(!super::summary(&app).contains("A44"));
        app.exec(cantus_core::Command::SetProjectTuning {
            tuning: Box::new(Tuning {
                a4_hz: 415.0,
                system: TuningSystem::Temperament {
                    id: Temperament::WerckmeisterIii,
                    key: 3,
                    follow_song_key: false,
                },
                map: None,
            }),
        });
        let line = super::summary(&app);
        assert!(
            line.ends_with(" \u{b7} Werckmeister III in E\u{266d} \u{b7} A415"),
            "{line}"
        );
        // The full form is as wide as the name and the whole line (none of it elided).
        let ctx = egui::Context::default();
        crate::design::install_fonts(&ctx);
        crate::design::install_style(&ctx);
        let mut widths = ([0.0f32; 4], 0.0f32, 0.0f32);
        crate::raster::shoot(&ctx, egui::vec2(800.0, 200.0), 1.0, 3, None, |ui| {
            let ctx = ui.ctx().clone();
            let s = super::Style::current();
            let w = super::brand_widths(&app, &ctx, &s);
            let sum = super::p::measure(&ctx, &line, super::Role::Label, 11.0, &s);
            let mut n = String::new();
            super::name_into(&app, &mut n);
            let name = super::p::measure(&ctx, &n, super::Role::Title, 13.0, &s);
            widths = (w, sum, name);
        });
        let (w, sum, name) = widths;
        assert!(
            w[0] >= super::LOGO_W + name + 1.0 + 8.0 + sum,
            "full {} < logo {} + name {name} + 8 + summary {sum}",
            w[0],
            super::LOGO_W
        );
    }
}
