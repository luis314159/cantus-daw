//! *Help ▸ About ▸ With thanks to the community* (round 50, the approved board
//! `docs/round50/design/about`): who asked for something that Cantus now has, by their
//! GitHub name, what it was and the version that brought it. With nobody in it, no band.
//!
//! [`SHIPPED`] repeats the *Shipped* table of `COMMUNITY.md`, the one public place where
//! people are named (and unnamed, if they ask); `tests/about_community.rs` holds the two
//! together, so nobody is thanked here who is not there.

use super::{para, Link};
use crate::docs::Doc;
use crate::i18n::t;
use crate::kit::glyph::{self, Glyph};
use crate::kit::text::{self, Elide, Policy, Role, Src, Text};
use crate::kit::{with_brush, Style};
use crate::views::{audio_parts as parts, hint, workspace_widgets as w};
use egui::{Align2, Color32, Id, Pos2, Rect, Response, Sense, Ui, Vec2};

/// Something asked for that shipped.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Shipped {
    /// The public GitHub name, without its @.
    pub who: &'static str,
    /// What they asked for, as a string key (its English is the table's in COMMUNITY.md).
    pub what: &'static str,
    /// The version that brought it, whole.
    pub version: &'static str,
}

/// Newest last, as in COMMUNITY.md.
pub const SHIPPED: &[Shipped] = &[
    Shipped {
        who: "kurotansan",
        what: "community.notes_between_tracks",
        version: "0.1.0-beta.26",
    },
    Shipped {
        who: "vgezer",
        what: "community.menus_fit",
        version: "0.1.0-beta.26",
    },
    Shipped {
        who: "Axel-Erfurt",
        what: "community.window_resized",
        version: "0.1.0-beta.26",
    },
    Shipped {
        who: "audio2000",
        what: "community.window_maximized",
        version: "0.1.0-beta.26",
    },
    Shipped {
        who: "westleyteng998",
        what: "community.conductor_score",
        version: "0.1.0-beta.26",
    },
    Shipped {
        who: "rjattrill",
        what: "community.printing_plugins",
        version: "0.1.0-beta.26",
    },
    Shipped {
        who: "randy100",
        what: "community.window_fills",
        version: "0.1.0-beta.26",
    },
];

/// A version as a line has room for it: "beta.26".
fn short(version: &str) -> &str {
    version.split_once('-').map_or(version, |(_, pre)| pre)
}

/// The accent, for words that open something, readable on the window's sheet.
fn link_ink(s: &Style) -> Color32 {
    crate::kit::color::ensure_contrast_all(s.t.highlight, &[s.t.menu, s.t.panel], 4.5)
}

/// Words that open a page: in the accent, underlined under the hand or with the keyboard on
/// them; Enter or Space opens them too.
fn link(ui: &mut Ui, rect: Rect, id: Id, words: &str, says: &str, arrow: bool) -> Response {
    let s = Style::current();
    let resp = ui.interact(rect, id, Sense::click());
    let resp = hint::said_with(resp, || says.to_string());
    let hot = resp.hovered() || resp.has_focus();
    with_brush(ui.painter(), |b| {
        let ink = if hot { s.t.text } else { link_ink(&s) };
        let room = if arrow {
            rect.with_max_x(rect.right() - 18.0 * s.k)
        } else {
            rect
        };
        let tx = Text::new(words, Role::Body, ink)
            .align(Align2::LEFT_CENTER)
            .policy(Policy::Elide(Elide::End));
        let painted = text::paint(b, room, &tx, s.tk());
        if let Some(r) = painted.map(|p| p.rect) {
            if hot {
                let y = b.snap(r.bottom());
                b.rect(
                    Rect::from_min_max(Pos2::new(r.left(), y - b.px()), Pos2::new(r.right(), y)),
                    crate::kit::Fill::Solid(ink),
                );
            }
            if arrow {
                let c = Pos2::new(r.right() + 11.0 * s.k, rect.center().y);
                let g = Rect::from_center_size(c, Vec2::splat(9.0 * s.k));
                glyph::paint(b, g, Glyph::Next, ink);
            }
        }
    });
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Link, true, says));
    resp
}

/// The band, when there is anybody to thank. Returns what was clicked.
pub(super) fn band(ui: &mut Ui, shipped: &'static [Shipped]) -> Option<Link> {
    if shipped.is_empty() {
        return None;
    }
    let s = Style::current();
    let k = s.k;
    let mut clicked = None;
    w::band(ui, Src::Key("community.band"));
    para(ui, &t("community.intro"), Role::Body, s.t.text_dim);
    let ctx = ui.ctx().clone();
    let wide =
        |words: &str, role: Role| text::measure(&ctx, &Text::new(words, role, s.t.text), s.tk()).x;
    // The names in one column and the versions in another, as wide as the longest; what was
    // asked for between them, on as many lines as it needs.
    let full = ui.available_width();
    let names = shipped
        .iter()
        .map(|x| wide(&format!("@{}", x.who), Role::Body))
        .fold(0.0, f32::max)
        .min(full * 0.4)
        + 2.0;
    let ends = shipped
        .iter()
        .map(|x| wide(short(x.version), Role::Label))
        .fold(0.0, f32::max)
        + 2.0;
    let gap = 24.0 * k;
    for (i, x) in shipped.iter().enumerate() {
        let what = t(x.what);
        let room = (full - names - ends - 2.0 * gap).max(60.0);
        let g = parts::wrapped(&ctx, &what, Role::Body, s.tk(), room, 4);
        let first = g.rows.first().map_or(18.0 * k, |r| r.height());
        let h = g.size().y.max(24.0 * k);
        let (row, _) = ui.allocate_exact_size(Vec2::new(full, h), Sense::hover());
        let top = row.top() + (24.0 * k - first).max(0.0) * 0.5;
        let line = Rect::from_min_size(row.min, Vec2::new(full, 24.0 * k));
        let who = format!("@{}", x.who);
        let says = crate::i18n::tf("community.open", &[("who", &x.who)]);
        let at = Rect::from_min_max(
            line.min,
            Pos2::new(
                line.left() + wide(&who, Role::Body).min(names) + 2.0,
                line.bottom(),
            ),
        );
        if link(ui, at, Id::new(("about-community", i)), &who, &says, false).clicked() {
            clicked = Some(Link::Profile(x.who));
        }
        with_brush(ui.painter(), |b| {
            let p = Pos2::new(b.snap(row.left() + names + gap), b.snap(top));
            b.text(p, g, s.t.text, 0.0);
            let _ = text::paint(
                b,
                Rect::from_min_max(Pos2::new(row.right() - ends, line.top()), line.max),
                &Text::new(short(x.version), Role::Label, s.t.text_dim)
                    .align(Align2::RIGHT_CENTER)
                    .policy(Policy::Elide(Elide::End)),
                s.tk(),
            );
        });
    }
    ui.add_space(2.0 * k);
    let ask = t("community.ask");
    let room = (wide(&ask, Role::Body) + 22.0 * k).min(full);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(full, 24.0 * k), Sense::hover());
    let rect = Rect::from_min_size(rect.min, Vec2::new(room, rect.height()));
    if link(ui, rect, Id::new("about-community-ask"), &ask, &ask, true).clicked() {
        clicked = Some(Link::Doc(Doc::RequestFeature));
    }
    clicked
}
