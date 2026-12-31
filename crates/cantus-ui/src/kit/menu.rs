//! `Menu` — FL 2026's menus: light rows of 22 pt on the dark app, section bands, a check
//! column at the left, chevrons for submenus at the right, shortcuts right-aligned. The
//! widget ([`widgets::menu_list`](super::widgets::menu_list)) reports a right-click on a
//! checkable item as a toggle that keeps the menu open.

use super::brush::{Brush, Fill};
use super::color::{shade, with_alpha};
use super::glyph::{self, Glyph};
use super::text::{self, Elide, Policy, Role, Src, Text};
use super::{Style, Tok};

/// The tokens a menu paints with (for inspect mode).
pub const TOKENS: &[Tok] = &[
    Tok::Menu,
    Tok::MenuBand,
    Tok::MenuHover,
    Tok::MenuText,
    Tok::MenuTextHover,
    Tok::Dark,
];
use egui::{Align2, Pos2, Rect, Vec2};

pub const ROW: f32 = 22.0;

// r46:input-well - rows painted in the quiet ink while still choosable (ADR 0176: an input
// another strip already records from, named at the row's right).
thread_local! {
    static TAKEN: std::cell::RefCell<Vec<usize>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Paint the menus drawn inside `f` with the rows `rows` in the quiet ink (an input already
/// taken), still choosable. // r46:input-well
pub fn with_taken_rows<R>(rows: &[usize], f: impl FnOnce() -> R) -> R {
    TAKEN.with(|t| {
        let mut t = t.borrow_mut();
        t.clear();
        t.extend_from_slice(rows);
    });
    let r = f();
    TAKEN.with(|t| t.borrow_mut().clear());
    r
}

/// Whether row `i` of the menu being painted is a taken one (`with_taken_rows`). // r46:input-well
pub(crate) fn taken(i: usize) -> bool {
    TAKEN.with(|t| t.borrow().contains(&i))
}

// r50:notes - rows that are a track of the song, led by its colour (ADR 0191).
thread_local! {
    static BARS: std::cell::RefCell<Vec<(usize, egui::Color32)>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

/// Paint the menus drawn inside `f` with a colour bar before the label of each row of `bars`
/// (the tracks of a list, in their colours). // r50:notes
pub fn with_colour_bars<R>(bars: &[(usize, egui::Color32)], f: impl FnOnce() -> R) -> R {
    BARS.with(|t| {
        let mut t = t.borrow_mut();
        t.clear();
        t.extend_from_slice(bars);
    });
    let r = f();
    BARS.with(|t| t.borrow_mut().clear());
    r
}

/// The room a bar and its gap take before a label, at 100 %. // r50:notes
const BAR_ROOM: f32 = 9.0;

/// How far row `i`'s label is moved by its colour bar (0 without one). // r50:notes
pub(super) fn bar_room(i: usize, s: &Style) -> f32 {
    let has = BARS.with(|t| t.borrow().iter().any(|(r, _)| *r == i));
    if has {
        s.s(BAR_ROOM)
    } else {
        0.0
    }
}

/// Row `i`'s colour bar at the start of its label's `rect`, faint for a row that cannot be
/// chosen; returns what is left for the words. // r50:notes
pub(super) fn colour_bar(b: &mut Brush, rect: Rect, i: usize, enabled: bool, s: &Style) -> Rect {
    let colour = BARS.with(|t| t.borrow().iter().find(|(r, _)| *r == i).map(|(_, c)| *c));
    let Some(c) = colour else {
        return rect;
    };
    let bar = Rect::from_min_max(
        Pos2::new(rect.left(), rect.center().y - s.s(6.0)),
        Pos2::new(rect.left() + s.s(3.0), rect.center().y + s.s(6.0)),
    );
    let c = if enabled { c } else { with_alpha(c, 0.55) };
    b.rrect(b.snap_rect(bar), s.s(1.0), Fill::Solid(c));
    Rect::from_min_max(Pos2::new(rect.left() + s.s(BAR_ROOM), rect.top()), rect.max)
}

pub const BAND: f32 = 18.0;
pub const SEPARATOR: f32 = 7.0;

/// A check-column mark.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Check {
    None,
    Off,
    On,
    Radio(bool),
    /// fx:colourways — a colourway's swatch (surface, accent, second voice), ringed when
    /// chosen: a radio row that shows what it picks.
    Swatch([egui::Color32; 3], bool),
    /// r51:panels — the app's own icon in the column (board 12, «Menú que enseña»), by the
    /// icon family's name (`kit::icons`: "undo", "slice", "pianoRoll", "plugins"…).
    Icon(&'static str),
    /// r51:panels — an action that deletes: the eraser in the column and its words in the
    /// destructive red. Put it last, after a separator.
    Danger,
    /// r51:conductor — a track's or a folder's colour, a bar in the column; `true` for the
    /// one in use, its row lit.
    Bar(egui::Color32, bool),
    /// r51:window — a switch that wears its icon (board W15's «Imán», «Seguir el cursor»):
    /// the icon lit in the focus colour when on, in the quiet ink when off.
    Lit(&'static str, bool),
}

/// fx:colourways — a swatch in the check column: three stripes, a ring when chosen.
pub fn swatch(
    b: &mut super::Brush,
    col: Rect,
    c: [egui::Color32; 3],
    on: bool,
    ink: egui::Color32,
    s: &super::Style,
) {
    let r = Rect::from_center_size(col.center(), Vec2::new(s.s(14.0), s.s(10.0)));
    let w = r.width() / 3.0;
    for (i, colour) in c.iter().enumerate() {
        let x = r.left() + w * i as f32;
        b.rect(
            Rect::from_min_max(Pos2::new(x, r.top()), Pos2::new(x + w, r.bottom())),
            super::Fill::Solid(*colour),
        );
    }
    b.rrect_stroke(
        r.expand(if on { s.s(1.5) } else { s.s(0.5) }),
        s.s(2.0),
        if on { s.s(1.2) } else { s.s(0.6) },
        ink,
    );
}

/// r51:conductor — a colour's bar in the check column.
pub fn mark_bar(b: &mut super::Brush, at: Pos2, c: egui::Color32, s: &super::Style) {
    let r = Rect::from_center_size(at, Vec2::new(s.s(3.0), s.s(11.0)));
    b.rrect(b.snap_rect(r), s.s(1.5), super::Fill::Solid(c));
}

/// One row of a menu.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Item<'a> {
    Action {
        label: Src<'a>,
        check: Check,
        shortcut: Option<&'a str>,
        submenu: bool,
        enabled: bool,
    },
    Band(Src<'a>),
    /// r51:panels — a line that tells, not an action: in the secondary ink, never lit under
    /// the hand, never chosen («Cantus Test ARA renders this clip»).
    Info(Src<'a>),
    Separator,
}

impl<'a> Item<'a> {
    pub fn action(label: Src<'a>) -> Item<'a> {
        Item::Action {
            label,
            check: Check::None,
            shortcut: None,
            submenu: false,
            enabled: true,
        }
    }

    /// Its height in `s` at 100 % (a recessed family's rows are `des-controls`' 24 pt, its
    /// headings 24 and its separators 9).
    pub fn height_in(&self, s: &Style) -> f32 {
        self.height_of(s.t.system.recessed())
    }

    fn height_of(&self, recessed: bool) -> f32 {
        if recessed {
            match self {
                Item::Action { .. } | Item::Info(_) => super::menu_slate::ROW,
                Item::Band(_) => super::menu_slate::HEAD,
                Item::Separator => super::menu_slate::SEP,
            }
        } else {
            match self {
                Item::Action { .. } | Item::Info(_) => ROW,
                Item::Band(_) => BAND,
                Item::Separator => SEPARATOR,
            }
        }
    }

    /// Its height at 100 % in the installed theme's system.
    fn height(&self) -> f32 {
        self.height_of(installed_recessed())
    }

    /// Whether a click can act on it.
    pub fn is_action(&self) -> bool {
        matches!(self, Item::Action { enabled: true, .. })
    }
}

/// r51:panels — what a row whose words are a well-known key wears in its column when its
/// menu gives it nothing (board 12: every menu gets the icons and the red, not only those
/// written for them): the app's own icon for the edit and view actions, and an action that
/// deletes or removes is [`Check::Danger`].
pub fn auto_check(label: Src<'_>) -> Option<Check> {
    let Src::Key(key) = label else {
        return None;
    };
    let icon = match key {
        "menu.undo" => Some("undo"),
        "menu.redo" => Some("redo"),
        "menu.cut" => Some("slice"),
        "menu.select_all" => Some("select"),
        "menu.settings" => Some("gear"),
        "menu.mixer" | "view.mixer" => Some("mixer"),
        "menu.piano_roll" | "view.piano_roll" => Some("pianoRoll"),
        "menu.browser" | "view.browser" => Some("browser"),
        "menu.rack" | "view.rack" => Some("rack"),
        "menu.inspector" | "view.inspector" => Some("inspector"),
        "menu.arrangement" | "view.arrangement" => Some("arrangement"),
        "menu.metronome" => Some("metronome"),
        "menu.loop" => Some("loop"),
        "menu.plugins" => Some("plugins"),
        _ => None,
    };
    if let Some(i) = icon {
        return Some(Check::Icon(i));
    }
    let last = key.rsplit('.').next().unwrap_or(key);
    let danger = matches!(last, "delete" | "remove" | "erase")
        || last.starts_with("delete_")
        || last.starts_with("remove_");
    danger.then_some(Check::Danger)
}

/// r51:panels — an icon of the family in a menu's check column `col`, `main` and `second`
/// its inks; the kit's own glyph where the family has no drawing of that size.
pub(super) fn icon(
    b: &mut Brush,
    col: Rect,
    name: &'static str,
    main: egui::Color32,
    second: egui::Color32,
    s: &Style,
) {
    let key = Rect::from_center_size(col.center(), Vec2::splat(s.s(18.0)));
    let inks = super::icons::Inks {
        main,
        second,
        rec: s.t.danger,
        cut: s.t.menu,
    };
    let _ = super::icons::paint_name(b, key, name, &inks, 1.0);
}

/// Whether the installed theme builds its keys recessed (Slate and its siblings).
fn installed_recessed() -> bool {
    super::tokens::current_system().recessed()
}

/// The sheet's padding at its top and foot in a system.
fn pad(recessed: bool) -> f32 {
    if recessed {
        super::menu_slate::PAD
    } else {
        4.0
    }
}

/// The height of a menu of `items` at scale `k`, frame included (the installed theme's
/// rows: a view measures with it and paints with the installed style).
pub fn height(items: &[Item<'_>], k: f32) -> f32 {
    let r = installed_recessed();
    items.iter().map(|i| i.height_of(r)).sum::<f32>() * k + 2.0 * pad(r) * k
}

/// The height of a menu of `items` in `s` (its density in), frame included.
pub fn height_in(items: &[Item<'_>], s: &Style) -> f32 {
    let (r, k) = (s.t.system.recessed(), s.d(1.0));
    items.iter().map(|i| i.height_of(r)).sum::<f32>() * k + 2.0 * pad(r) * k
}

/// The rect of row `i` in a menu of `items` occupying `rect`, in `s`.
pub fn row_in(rect: Rect, items: &[Item<'_>], s: &Style, i: usize) -> Rect {
    let (r, k) = (s.t.system.recessed(), s.d(1.0));
    let y = rect.top() + pad(r) * k + items[..i].iter().map(|it| it.height_of(r)).sum::<f32>() * k;
    Rect::from_min_size(
        Pos2::new(rect.left() + 4.0 * k, y),
        Vec2::new(rect.width() - 8.0 * k, items[i].height_of(r) * k),
    )
}

/// The rect of row `i` in a menu occupying `rect`.
pub fn row(rect: Rect, items: &[Item<'_>], k: f32, i: usize) -> Rect {
    let r = installed_recessed();
    let y = rect.top() + pad(r) * k + items[..i].iter().map(|it| it.height_of(r)).sum::<f32>() * k;
    Rect::from_min_size(
        Pos2::new(rect.left() + 4.0 * k, y),
        Vec2::new(rect.width() - 8.0 * k, items[i].height() * k),
    )
}

/// Paint a menu in `rect` with `hovered` highlighted.
pub fn paint(b: &mut Brush, rect: Rect, s: &Style, items: &[Item<'_>], hovered: Option<usize>) {
    if s.t.system.recessed() {
        super::menu_slate::paint(b, rect, s, items, hovered, true);
        return;
    }
    b.register(rect, "menu", TOKENS, &[]);
    let t = &s.t;
    let rect = b.snap_rect(rect);
    let r = s.r(3.0);
    // Floating: a soft shadow, a hairline frame, the light face.
    b.rrect_soft(
        rect.translate(Vec2::new(0.0, s.s(3.0))),
        r + s.s(4.0),
        Fill::Solid(with_alpha(
            t.dark_shade,
            s.t.depth.min(1.0) * if t.dark { 0.40 } else { 0.16 },
        )),
        s.s(12.0),
    );
    b.rrect(rect, r, Fill::Solid(shade(t.menu, -0.22)));
    b.rrect(
        rect.shrink(b.px()),
        (r - b.px()).max(0.0),
        Fill::V(shade(t.menu, 0.015), shade(t.menu, -0.015)),
    );
    let dim = with_alpha(t.menu_text, 0.72);
    for (i, it) in items.iter().enumerate() {
        let rr = b.snap_rect(row_in(rect, items, s, i));
        match *it {
            Item::Separator => {
                b.hline(
                    rr.left() + s.s(6.0),
                    rr.right() - s.s(6.0),
                    b.snap_mid(rr.center().y),
                    b.px(),
                    shade(t.menu, -0.16),
                );
            }
            Item::Band(label) => {
                b.rect(rr, Fill::Solid(t.menu_band));
                let tt = Text {
                    src: label,
                    role: Role::Section,
                    caps: true,
                    align: Align2::LEFT_CENTER,
                    policy: Policy::Elide(Elide::End),
                    color: t.menu_text,
                };
                let _ = text::paint(b, rr.shrink2(Vec2::new(s.s(8.0), 0.0)), &tt, s.tk());
            }
            Item::Info(label) => {
                let tt = Text {
                    src: label,
                    role: Role::Body,
                    caps: false,
                    align: Align2::LEFT_CENTER,
                    policy: Policy::Elide(Elide::End),
                    color: dim,
                };
                let lr = Rect::from_min_max(Pos2::new(rr.left() + s.s(22.0), rr.top()), rr.max);
                let _ = text::paint(b, lr, &tt, s.tk());
            }
            Item::Action {
                label,
                check,
                shortcut,
                submenu,
                enabled,
            } => {
                let check = match check {
                    Check::None => auto_check(label).unwrap_or(Check::None),
                    c => c,
                };
                let hot = enabled && hovered == Some(i);
                if hot {
                    b.rrect(
                        rr,
                        s.s(2.0),
                        Fill::V(shade(t.menu_hover, 0.03), shade(t.menu_hover, -0.02)),
                    );
                }
                let ink = if hot { t.menu_text_hover } else { t.menu_text };
                let ink = if check == Check::Danger {
                    super::color::ensure_contrast(
                        t.destructive,
                        if hot { t.menu_hover } else { t.menu },
                        4.5,
                    )
                } else {
                    ink
                };
                let ink = if enabled { ink } else { with_alpha(ink, 0.45) };
                let ink = if enabled && !hot && taken(i) {
                    dim
                } else {
                    ink
                }; // r46:input-well
                let col = Rect::from_min_size(rr.min, Vec2::new(s.s(22.0), rr.height()));
                match check {
                    Check::On => glyph::paint(b, col.shrink(s.s(5.0)), Glyph::Check, ink),
                    Check::Off => {}
                    Check::Radio(on) => {
                        b.circle_stroke(col.center(), s.s(4.0), s.s(1.2), ink);
                        if on {
                            b.circle(col.center(), s.s(2.2), Fill::Solid(ink));
                        }
                    }
                    Check::None => {}
                    Check::Swatch(c, on) => swatch(b, col, c, on, ink, s), // fx:colourways
                    Check::Icon(name) => icon(b, col, name, ink, dim, s),
                    Check::Danger => icon(b, col, "erase", ink, ink, s),
                    Check::Bar(c, _) => mark_bar(b, col.center(), c, s),
                    Check::Lit(name, on) => {
                        let main = if on && enabled { t.focus } else { dim };
                        icon(b, col, name, main, dim, s)
                    }
                }
                let mut right = rr.right() - s.s(8.0);
                if submenu {
                    let g = Rect::from_center_size(
                        Pos2::new(right - s.s(4.0), rr.center().y),
                        Vec2::splat(s.s(10.0)),
                    );
                    glyph::paint(b, g, Glyph::Menu, ink);
                    right = g.left() - s.s(4.0);
                }
                if let Some(sc) = shortcut {
                    let w = text::measure(b.ctx(), &Text::new(sc, Role::Body, ink), s.tk()).x;
                    let sr = Rect::from_min_max(
                        Pos2::new(right - w, rr.top()),
                        Pos2::new(right, rr.bottom()),
                    );
                    let _ = text::paint(
                        b,
                        sr,
                        &Text::new(sc, Role::Body, if hot { ink } else { dim })
                            .align(Align2::RIGHT_CENTER),
                        // At the size it was measured at.
                        s.tk(),
                    );
                    right = sr.left() - s.s(12.0);
                }
                let lr = Rect::from_min_max(
                    Pos2::new(col.right(), rr.top()),
                    Pos2::new(right, rr.bottom()),
                );
                let lr = colour_bar(b, lr, i, enabled, s); // r50:notes
                let tt = Text {
                    src: label,
                    role: Role::Body,
                    caps: false,
                    align: Align2::LEFT_CENTER,
                    policy: Policy::Elide(Elide::End),
                    color: ink,
                };
                let _ = text::paint(b, lr, &tt, s.tk());
            }
        }
    }
}

/// The width a menu of `items` needs for every row to read whole (round 39, ADR 0109): the
/// check column, the words, the key and the chevron with their gaps, the frame's insets.
pub fn width(ctx: &egui::Context, items: &[Item<'_>], s: &Style) -> f32 {
    if s.t.system.recessed() {
        return super::menu_slate::width(ctx, items, s);
    }
    let measure = |src: Src<'_>, role: Role, caps: bool| {
        let t = Text {
            src,
            role,
            caps,
            align: Align2::LEFT_CENTER,
            policy: Policy::Elide(Elide::End),
            color: s.t.menu_text,
        };
        text::measure(ctx, &t, s.tk()).x
    };
    let inset = s.s(8.0);
    items
        .iter()
        .enumerate()
        .map(|(i, it)| match *it {
            Item::Separator => 0.0,
            Item::Band(label) => inset + s.s(16.0) + measure(label, Role::Section, true),
            Item::Info(label) => inset + s.s(22.0) + measure(label, Role::Body, false) + s.s(8.0),
            Item::Action {
                label,
                shortcut,
                submenu,
                ..
            } => {
                let key = shortcut.map_or(0.0, |sc| {
                    s.s(12.0) + measure(Src::Str(sc), Role::Body, false)
                });
                let chevron = if submenu { s.s(18.0) } else { 0.0 };
                let label = bar_room(i, s) + measure(label, Role::Body, false);
                inset + s.s(22.0) + label + key + chevron + s.s(8.0)
            }
        })
        .fold(0.0, f32::max)
        + s.s(2.0)
}

/// A popup's contents kept inside the window (round 39, `des-controls`' overflow): a menu
/// taller than the window scrolls (the wheel, or the keys walking it) instead of running
/// off its foot; egui's popup then keeps the whole sheet on the screen, flipping it above
/// its anchor where there is no room under it.
pub fn fit<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let room = (ui.ctx().content_rect().height() - 2.0 * FIT_MARGIN).max(80.0);
    fit_in(ui, room, false, add)
}

/// [`fit`] for a popup with `room` points for its whole sheet (its frame's margins and edge
/// counted): its rows scroll in what is left. A menu opened under a key passes the room
/// under the key ([`room_under`]), so it is never too tall to open there. `from_top`: the
/// frame it opens, its rows start at their head again (not where they were last scrolled).
pub fn fit_in<R>(
    ui: &mut egui::Ui,
    room: f32,
    from_top: bool,
    add: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    let edge = ui.spacing().menu_margin.sum().y + 2.0;
    let room = (room - edge).max(80.0);
    // `min_scrolled_height` too: a popup's first frame (egui's sizing pass) measures it in
    // `default_area_size` (400 pt tall), and the scroll area took those 400 as its room —
    // a menu taller than that scrolled in a window with room for all of it (the View menu,
    // 2026-11-11). With both, it is as tall as its content up to its room.
    let mut area = egui::ScrollArea::vertical()
        .id_salt("cantus-menu-fit")
        .max_height(room)
        .min_scrolled_height(room)
        .auto_shrink([true, true]);
    if from_top {
        area = area.vertical_scroll_offset(0.0);
    }
    area.show(ui, add).inner
}

/// The room a popup opened `gap` points under `key` has, down to the window's margin.
pub fn room_under(ctx: &egui::Context, key: Rect, gap: f32) -> f32 {
    ctx.content_rect().bottom() - FIT_MARGIN - (key.bottom() + gap)
}

/// What [`fit`] leaves between a menu and the window's edges, in points.
pub const FIT_MARGIN: f32 = 8.0;

/// Where a list `h` tall opens from `opener` (the control that opened it), its top-left at
/// `anchor` (usually under the opener), in the window's `screen`: the place and the height
/// the list has there (less than `h` when it must scroll). Under its opener when it fits
/// there, above it when it fits there instead; else it scrolls, under its opener while
/// eight `row`s find room there, else above it (review 2 of round 40, R2-B6). It never
/// covers its opener (beta.14: a list raised over its field hid what it was a list of;
/// it was raised until the window held it whole). Every popup list
/// anchored on a control places itself here (GitHub issue #1: the instruments' preset
/// list opened at the window's right edge, away from its well).
pub fn place(screen: Rect, anchor: Pos2, opener: Rect, h: f32, row: f32) -> (Pos2, f32) {
    let m = FIT_MARGIN;
    let below = screen.bottom() - m - anchor.y;
    let above = opener.top() - (screen.top() + m);
    if h <= below {
        (anchor, h)
    } else if h <= above {
        (Pos2::new(anchor.x, opener.top() - h), h)
    } else if below >= above.min(row * 8.0) {
        (anchor, below.max(row * 2.0))
    } else {
        (Pos2::new(anchor.x, opener.top() - above), above)
    }
}

/// Where a field's list `h` tall (its sheet's edges counted), `w` wide, opens from `field`
/// in the window's `screen`: its top-left and the height it has there (less than `h` when
/// it must scroll). A dropdown never covers the field that opened it (beta.14, the owner:
/// the audio popover's *Input device* list rose over the *Driver* row, its rows on the
/// rows beneath): under the field when it fits there, above it when it fits there
/// instead, else on the side with more room, scrolling (under it while eight `row`s find
/// room there). Its left edge is the field's, moved left only as far as the window's
/// right edge asks.
pub fn place_beside(screen: Rect, field: Rect, w: f32, h: f32, row: f32) -> (Pos2, f32) {
    let m = FIT_MARGIN;
    let gap = DROP_GAP;
    let below = screen.bottom() - m - (field.bottom() + gap);
    let above = (field.top() - gap) - (screen.top() + m);
    let x = field
        .left()
        .min(screen.right() - m - w)
        .max(screen.left() + m);
    let under = |room: f32| (Pos2::new(x, field.bottom() + gap), room);
    let over = |room: f32| (Pos2::new(x, field.top() - gap - room), room);
    if h <= below {
        under(h)
    } else if h <= above {
        over(h)
    } else if below >= above.min(row * 8.0) {
        under(below.max(row * 2.0))
    } else {
        over(above)
    }
}

/// The gap between a field and its open list, in points.
pub const DROP_GAP: f32 = 2.0;

/// What [`dropdown`] reports: the rows' clicks, the sheet's rect (the whole of what is the
/// list's: a press on its edge or its scroll bar is not elsewhere) and the rows' rect.
#[derive(Copy, Clone, Debug)]
pub struct Dropped {
    pub clicks: super::widgets::MenuClicks,
    pub sheet: Rect,
    pub rows: Rect,
}

/// A field's open list (every combo of the app: Settings' lists, the audio popover's, the
/// inspector's, the units', the dialogs'): `items` on the kit's popup sheet — opaque, its
/// frame and shadow ([`super::automate::frame`]) — placed by [`place_beside`] from where
/// `field` is drawn **this frame** (a list kept at the place its field had when it was
/// clicked was left behind when the page moved), scrolling when the window is shorter
/// than the list, in an area `id` on `order`. `extra` paints over the rows (the cores
/// list's engines).
pub fn dropdown(
    ctx: &egui::Context,
    id: egui::Id,
    order: egui::Order,
    field: Rect,
    items: &[Item<'_>],
    width: f32,
    extra: impl FnOnce(&mut egui::Ui, Rect),
) -> Dropped {
    let s = Style::current();
    let width = width.max(field.width()).max(self::width(ctx, items, &s));
    let h = height_in(items, &s);
    let sheet = super::automate::frame();
    let edge = sheet.total_margin().sum() + Vec2::splat(2.0);
    let screen = ctx.content_rect();
    let (at, room) = place_beside(screen, field, width + edge.x, h + edge.y, s.d(ROW));
    let room = (room - edge.y).max(s.d(ROW) * 2.0);
    let mut rows = Rect::NOTHING;
    let area = egui::Area::new(id)
        .order(order)
        .fixed_pos(at)
        .constrain(false)
        .show(ctx, |ui| {
            sheet
                .show(ui, |ui| {
                    egui::ScrollArea::vertical()
                        .id_salt(id.with("scroll"))
                        .max_height(room)
                        .min_scrolled_height(room.min(h))
                        .show(ui, |ui| {
                            let (resp, c) = super::widgets::menu_list(ui, items, width);
                            rows = resp.rect;
                            extra(ui, resp.rect);
                            c
                        })
                        .inner
                })
                .inner
        });
    Dropped {
        clicks: area.inner,
        sheet: area.response.rect,
        rows,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: Rect = Rect {
        min: Pos2::new(0.0, 0.0),
        max: Pos2::new(800.0, 600.0),
    };

    fn field(y: f32) -> Rect {
        Rect::from_min_size(Pos2::new(100.0, y), Vec2::new(300.0, 24.0))
    }

    #[test]
    fn a_dropdown_opens_under_its_field_above_it_or_scrolling_never_over_it() {
        // Room under it: under it, whole.
        let f = field(100.0);
        let (at, h) = place_beside(SCREEN, f, 320.0, 200.0, 22.0);
        assert_eq!((at, h), (Pos2::new(100.0, f.bottom() + DROP_GAP), 200.0));
        // No room under it, room above: above it, whole.
        let f = field(500.0);
        let (at, h) = place_beside(SCREEN, f, 320.0, 200.0, 22.0);
        assert_eq!(h, 200.0);
        assert_eq!(at.y + h, f.top() - DROP_GAP);
        // Room on neither side: it scrolls on the larger, and never covers the field.
        for y in [150.0, 280.0, 420.0] {
            let f = field(y);
            let (at, h) = place_beside(SCREEN, f, 320.0, 900.0, 22.0);
            let list = Rect::from_min_size(at, Vec2::new(320.0, h));
            assert!(h < 900.0, "it scrolls");
            assert!(!list.intersects(f), "{list:?} covers {f:?}");
            assert!(SCREEN.contains_rect(list), "{list:?} runs off the window");
        }
        // At the window's right edge: moved left just enough.
        let f = Rect::from_min_size(Pos2::new(700.0, 100.0), Vec2::new(90.0, 24.0));
        let (at, _) = place_beside(SCREEN, f, 320.0, 100.0, 22.0);
        assert_eq!(at.x, 800.0 - FIT_MARGIN - 320.0);
    }

    #[test]
    fn an_anchored_list_never_rises_over_its_opener() {
        // Taller than the room on either side of its opener, short enough for the window:
        // round 40 raised it over the opener; it scrolls beside it now.
        let opener = field(300.0);
        let (at, h) = place(SCREEN, opener.left_bottom(), opener, 500.0, 22.0);
        let list = Rect::from_min_size(at, Vec2::new(300.0, h));
        assert!(
            !list.intersects(opener.shrink(0.5)),
            "{list:?} over {opener:?}"
        );
    }
}
