//! Menus in a recessed family (round 39, `des-controls`' menu sheet, owner-approved): a
//! raised sheet (6-pt corners, one soft shadow, a 1-px edge), rows of 24 pt, a 26-pt
//! column at the left for the check or the radio dot so labels align either way, the
//! shortcut at the right in ink 2 (round 43; ink 3 before), a submenu's chevron in its place;
//! round 51 (board 12, «Menú que enseña»): the column holds the app's own icons as well as
//! the checks, a line that only tells is in ink 2 and never lit, an action that deletes is in
//! the destructive red with the eraser, last; a section is a quiet
//! heading in ink 3, title case — never a capital bar; the hover an inset pill of the
//! accent at 24 % (Paper 13 %); a disabled row stays, in ink 4 held at [`DISABLED_ROW`], so
//! its key is still learnt.
//!
//! Several lists in one popup are one menu: inside a popup the popup's frame is the sheet
//! ([`super::automate::frame`]) and a list paints its rows only.

use super::brush::{Brush, Fill};
use super::color::mix;
use super::menu::{row_in, Check, Item};
use super::text::{self, Elide, Policy, Role, Src, Text};
use super::{Style, Tok};
use egui::{Align2, Color32, Pos2, Rect};

/// The tokens a Slate menu paints with (for inspect mode).
pub const TOKENS: &[Tok] = &[
    Tok::Menu,
    Tok::MenuText,
    Tok::Placeholder,
    Tok::Disabled,
    Tok::Focus,
    Tok::GridBar,
    Tok::Dark,
];

/// A row, a heading and a separator, and the sheet's padding at top and foot (points).
pub const ROW: f32 = 24.0;
pub const HEAD: f32 = 24.0;
pub const SEP: f32 = 9.0;
pub const PAD: f32 = 5.0;
/// The check and icon column (round 51: 32, room for a 18-pt icon; 26 before).
pub const GUTTER: f32 = 32.0;

/// How far a disabled row's words stand from the sheet (WCAG contrast): off, still legible.
pub const DISABLED_ROW: f32 = 2.6;

/// The sheet's edge: a step of ink over the face (Night), the line (Paper).
pub fn edge(s: &Style) -> Color32 {
    if s.t.dark {
        mix(s.t.menu, s.t.text, 0.09)
    } else {
        // r40:look — Paper's crisper hairline (round 39's `line` by the shots' switch).
        super::dialog::sheet_edge(&s.t)
    }
}

/// The sheet's corner radius.
pub fn radius(s: &Style) -> f32 {
    s.s(6.0)
}

/// The hover's pill.
pub fn hover_fill(s: &Style) -> Color32 {
    let paper = if super::dialog::paper_polish(&s.t) {
        0.17
    } else {
        0.13
    };
    mix(s.t.menu, s.t.focus, if s.t.dark { 0.24 } else { paper })
}

/// An action that deletes: the destructive red, held at 4.5:1 on the sheet (and on the
/// hover's pill when `hot`).
pub fn danger_ink(s: &Style, hot: bool) -> Color32 {
    let ground = if hot { hover_fill(s) } else { s.t.menu };
    super::color::ensure_contrast(s.t.destructive, ground, 4.5)
}

/// The sheet alone: one soft shadow (0 6 18 at 50 %, Paper 18 %), the face, its edge.
pub fn sheet(b: &mut Brush, rect: Rect, s: &Style) {
    let r = radius(s);
    super::dialog::sheet_shadow(b, rect, r, s, 6.0, 9.0, (0.50, 0.18));
    b.rrect(rect, r, Fill::Solid(edge(s)));
    b.rrect(
        rect.shrink(b.px()),
        (r - b.px()).max(0.0),
        Fill::Solid(s.t.menu),
    );
}

/// Paint a menu in `rect`; `sheet` draws its own sheet (off inside a popup whose frame is
/// the sheet).
pub fn paint(
    b: &mut Brush,
    rect: Rect,
    s: &Style,
    items: &[Item<'_>],
    hovered: Option<usize>,
    with_sheet: bool,
) {
    b.register(rect, "menu", TOKENS, &[]);
    let rect = b.snap_rect(rect);
    if with_sheet {
        sheet(b, rect, s);
    }
    let t = &s.t;
    let px = b.px();
    for (i, it) in items.iter().enumerate() {
        let rr = b.snap_rect(row_in(rect, items, s, i));
        match *it {
            Item::Separator => {
                b.hline(
                    rr.left() + s.s(6.0),
                    rr.right() - s.s(6.0),
                    b.snap_mid(rr.center().y),
                    px,
                    if super::dialog::paper_polish(t) {
                        mix(t.menu, t.text, 0.16)
                    } else {
                        mix(t.menu, t.disabled, if t.dark { 0.5 } else { 0.45 })
                    },
                );
            }
            Item::Band(label) => {
                let tt = Text {
                    src: label,
                    role: Role::Section,
                    caps: false,
                    align: Align2::LEFT_BOTTOM,
                    policy: Policy::Elide(Elide::End),
                    color: t.placeholder,
                };
                let lr = Rect::from_min_max(
                    Pos2::new(rr.left() + s.s(8.0), rr.top()),
                    Pos2::new(rr.right() - s.s(8.0), rr.bottom() - s.s(4.0)),
                );
                let _ = text::paint(b, lr, &tt, s.tk() * 10.5 / 11.0);
            }
            Item::Info(label) => {
                let tt = Text {
                    src: label,
                    role: Role::Body,
                    caps: false,
                    align: Align2::LEFT_CENTER,
                    policy: Policy::Elide(Elide::End),
                    color: super::color::ensure_contrast(t.text_dim, t.menu, 4.5),
                };
                let lr = Rect::from_min_max(
                    Pos2::new(rr.left() + s.s(GUTTER - 4.0), rr.top()),
                    Pos2::new(rr.right() - s.s(8.0), rr.bottom()),
                );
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
                    Check::None => super::menu::auto_check(label).unwrap_or(Check::None),
                    c => c,
                };
                let hot = enabled && hovered == Some(i);
                if hot {
                    b.rrect(rr, s.s(4.0), Fill::Solid(hover_fill(s)));
                }
                // Round 43, `polish` (the second sweep): a disabled row in an ink that reads as
                // off but still reads — 2.6:1 on the sheet in every theme (it stays so its
                // key is learnt; at 1.3:1 nobody could) — and the shortcuts in ink 2, text at
                // 4.5:1 (ink 3 measured 3.3-3.6:1 on the raised sheet).
                // Round 43 (a review on Paper: a disabled row "in accent blue reads as a link"):
                // the off ink keeps little of its hue, so off reads as off, never as chosen.
                let off = {
                    let mut h = super::color::Hsl::of(super::color::opaque(t.disabled));
                    h.s *= 0.3;
                    super::color::ensure_contrast(h.rgb(), t.menu, DISABLED_ROW)
                };
                let ink = if enabled { t.menu_text } else { off };
                // r51:panels — an action that deletes, in the destructive red (4.5:1 on the
                // sheet and on the hover's pill).
                let ink = if enabled && check == Check::Danger {
                    danger_ink(s, hot)
                } else {
                    ink
                };
                // r46:input-well - a taken row (ADR 0176) in ink 2: it reads as in use.
                let ink = if enabled && !hot && super::menu::taken(i) {
                    super::color::ensure_contrast(t.placeholder, t.menu, 4.5)
                } else {
                    ink
                };
                // On the hovered row's pill, in the row's own hovered ink (ink 2 read 3.5:1
                // there), held at 4.5:1 on the pill itself (round 43: on Paper the hovered ink
                // went near-white on a light pill).
                let quiet = if hot {
                    super::color::ensure_contrast(t.menu_text_hover, hover_fill(s), 4.5)
                } else if enabled {
                    t.text_dim
                } else {
                    off
                };
                let cx = rr.left() + s.s(13.0);
                let cy = rr.center().y;
                match check {
                    Check::On => {
                        let w = s.s(4.5);
                        b.polyline(
                            &[
                                Pos2::new(cx - w, cy),
                                Pos2::new(cx - w * 0.3, cy + w * 0.7),
                                Pos2::new(cx + w, cy - w * 0.75),
                            ],
                            s.s(1.6),
                            if enabled { t.focus } else { t.disabled },
                        );
                    }
                    Check::Radio(true) => {
                        b.circle(
                            Pos2::new(cx, cy),
                            s.s(3.0),
                            Fill::Solid(if enabled { t.focus } else { t.disabled }),
                        );
                    }
                    Check::Radio(false) => {
                        b.circle_stroke(
                            Pos2::new(cx, cy),
                            s.s(3.5),
                            px,
                            mix(t.menu, t.placeholder, 0.6),
                        );
                    }
                    Check::Off | Check::None => {}
                    Check::Icon(name) => {
                        let col = Rect::from_center_size(
                            Pos2::new(cx, cy),
                            egui::Vec2::new(s.s(22.0), rr.height()),
                        );
                        let main = if hot {
                            super::color::ensure_contrast(t.menu_text_hover, hover_fill(s), 4.5)
                        } else {
                            ink
                        };
                        super::menu::icon(b, col, name, main, quiet, s);
                    }
                    Check::Danger => {
                        let col = Rect::from_center_size(
                            Pos2::new(cx, cy),
                            egui::Vec2::new(s.s(22.0), rr.height()),
                        );
                        super::menu::icon(b, col, "erase", ink, ink, s);
                    }
                    Check::Bar(c, _) => super::menu::mark_bar(b, Pos2::new(cx, cy), c, s),
                    // r51:window — a switch wearing its icon: lit when on.
                    Check::Lit(name, on) => {
                        let col = Rect::from_center_size(
                            Pos2::new(cx, cy),
                            egui::Vec2::new(s.s(22.0), rr.height()),
                        );
                        let main = if on && enabled { t.focus } else { quiet };
                        super::menu::icon(b, col, name, main, quiet, s);
                    }
                    // fx:colourways
                    Check::Swatch(c, on) => {
                        let col = Rect::from_center_size(
                            Pos2::new(cx, cy),
                            egui::Vec2::new(s.s(20.0), rr.height()),
                        );
                        super::menu::swatch(b, col, c, on, if on { t.focus } else { quiet }, s);
                    }
                }
                let mut right = rr.right() - s.s(8.0);
                if submenu {
                    let (x, h) = (rr.right() - s.s(10.0), s.s(3.5));
                    b.polyline(
                        &[
                            Pos2::new(x - s.s(2.0), cy - h),
                            Pos2::new(x + s.s(2.0), cy),
                            Pos2::new(x - s.s(2.0), cy + h),
                        ],
                        s.s(1.25),
                        if hot { t.menu_text } else { t.placeholder },
                    );
                    right = x - s.s(8.0);
                } else if let Some(sc) = shortcut {
                    let st = Text::new(sc, Role::Label, quiet).align(Align2::RIGHT_CENTER);
                    let w = text::measure(b.ctx(), &st, s.tk()).x;
                    let sr = Rect::from_min_max(
                        Pos2::new(right - w - 1.0, rr.top()),
                        Pos2::new(right, rr.bottom()),
                    );
                    let _ = text::paint(b, sr, &st, s.tk());
                    right = sr.left() - s.s(12.0);
                }
                let lr = Rect::from_min_max(
                    Pos2::new(rr.left() + s.s(GUTTER - 4.0), rr.top()),
                    Pos2::new(right, rr.bottom()),
                );
                let lr = super::menu::colour_bar(b, lr, i, enabled, s); // r50:notes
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

/// The width a Slate menu of `items` needs for every row to read whole.
pub fn width(ctx: &egui::Context, items: &[Item<'_>], s: &Style) -> f32 {
    let measure = |src: Src<'_>, role: Role, k: f32| {
        let t = Text {
            src,
            role,
            caps: false,
            align: Align2::LEFT_CENTER,
            policy: Policy::Elide(Elide::End),
            color: s.t.menu_text,
        };
        text::measure(ctx, &t, k).x
    };
    items
        .iter()
        .enumerate()
        .map(|(i, it)| match *it {
            Item::Separator => 0.0,
            Item::Band(label) => {
                s.s(4.0 + 8.0 + 8.0 + 4.0) + measure(label, Role::Section, s.tk() * 10.5 / 11.0)
            }
            Item::Info(label) => {
                s.s(4.0 + GUTTER - 4.0 + 8.0 + 4.0) + measure(label, Role::Body, s.tk())
            }
            Item::Action {
                label,
                shortcut,
                submenu,
                ..
            } => {
                let tail = if submenu {
                    s.s(18.0)
                } else {
                    shortcut.map_or(0.0, |sc| {
                        s.s(12.0) + measure(Src::Str(sc), Role::Label, s.tk()) + 1.0
                    })
                };
                let label = super::menu::bar_room(i, s) + measure(label, Role::Body, s.tk());
                s.s(4.0 + GUTTER - 4.0) + label + tail + s.s(8.0 + 4.0)
            }
        })
        .fold(0.0, f32::max)
        + s.s(2.0)
}

#[cfg(test)]
mod row_ink_tests {
    use super::DISABLED_ROW;
    use crate::kit::color::{contrast, ensure_contrast};

    /// Round 43, `polish`: in every theme a menu's shortcut reads as text on its sheet, and a
    /// disabled row reads as off but legible — never the 1.3:1 the second sweep measured.
    #[test]
    fn shortcuts_read_and_disabled_rows_are_off_but_legible_in_every_theme() {
        let mut bad = Vec::new();
        for (id, make) in crate::kit::appearance::PRESETS {
            let t = make().kit_tokens();
            let short = contrast(t.text_dim, t.menu);
            if short < 4.5 {
                bad.push(format!("{id}: a shortcut at {short:.2}:1"));
            }
            let off = ensure_contrast(t.disabled, t.menu, DISABLED_ROW);
            let c = contrast(off, t.menu);
            if c + 1e-3 < DISABLED_ROW {
                bad.push(format!("{id}: a disabled row at {c:.2}:1"));
            }
            if c >= contrast(t.menu_text, t.menu) {
                bad.push(format!("{id}: a disabled row as strong as an enabled one"));
            }
        }
        assert!(
            bad.is_empty(),
            "{}",
            bad.join(
                "
"
            )
        );
    }
}
