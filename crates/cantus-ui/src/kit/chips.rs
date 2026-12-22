//! `Chips` — a row of choice chips (round 51, the boards' «Oscuro · Claro · Como el sistema»,
//! «Original · Del tema · Del icono»): each choice its own key as wide as its word, 4 pt
//! apart; the chosen one lit in the toolbar's lit key, its word in the text's ink; the
//! others on the well in the secondary ink. Where a row of few choices reads better than a
//! segmented well stretched across the page.
//!
//! The lit and hovered keys are worked out from the theme's tokens (`toolbar.key_on`,
//! `toolbar.key_hover` in the design tools' `resolve.py`), never a hex.

use super::color::mix;
use super::text::{self, Elide, Policy, Role, Src, Text};
use super::{focus_ring, with_brush, Fill, Style, Tok, Tokens};
use egui::{Align2, Color32, Pos2, Rect, Response, Sense, Ui, Vec2};

/// The tokens a chip row paints with (for inspect mode).
pub const TOKENS: &[Tok] = &[
    Tok::Toolbar,
    Tok::Selection,
    Tok::Well,
    Tok::Text,
    Tok::TextDim,
    Tok::Disabled,
    Tok::Focus,
];

/// The toolbar's lit key: the toolbar a quarter of the way to the selection.
pub fn key_on(t: &Tokens) -> Color32 {
    mix(t.toolbar, t.selection, 0.24)
}

/// A key under the hand: the well a step toward the text.
pub fn key_hover(t: &Tokens) -> Color32 {
    mix(t.well, t.text, 0.07)
}

/// The chips' height, in points at 100 %.
pub const HEIGHT: f32 = 24.0;
/// The room beside a chip's word, in points at 100 % (both sides together).
pub const PAD: f32 = 24.0;
/// Between two chips.
pub const GAP: f32 = 4.0;

/// The width each chip takes, at the style's scale.
pub fn widths(ctx: &egui::Context, labels: &[Src<'_>], s: &Style) -> Vec<f32> {
    labels
        .iter()
        .map(|l| {
            let w = text::measure(
                ctx,
                &Text {
                    src: *l,
                    ..Text::new("", Role::Control, s.t.text)
                },
                s.tk(),
            )
            .x;
            w + PAD * s.k
        })
        .collect()
}

/// A row of chips; `sel` is the chosen one. A click chooses (the response says it
/// changed); `enabled` false greys the row and takes no click. `tip` names the row for the
/// help line.
pub fn chips(
    ui: &mut Ui,
    sel: &mut usize,
    labels: &[Src<'_>],
    enabled: bool,
    tip: &str,
) -> Response {
    let s = Style::current();
    let k = s.k;
    let ws = widths(ui.ctx(), labels, &s);
    let total = ws.iter().sum::<f32>() + GAP * k * (ws.len().saturating_sub(1)) as f32;
    let (rect, mut resp) = ui.allocate_exact_size(
        Vec2::new(total, HEIGHT * k),
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    let mut rects = Vec::with_capacity(ws.len());
    let mut x = rect.left();
    for w in &ws {
        rects.push(Rect::from_min_size(
            Pos2::new(x, rect.top()),
            Vec2::new(*w, rect.height()),
        ));
        x += w + GAP * k;
    }
    let hover = resp
        .hover_pos()
        .and_then(|p| rects.iter().position(|r| r.contains(p)));
    if enabled && resp.clicked() {
        if let Some(i) = resp
            .interact_pointer_pos()
            .and_then(|p| rects.iter().position(|r| r.contains(p)))
        {
            if i != *sel {
                *sel = i;
                resp.mark_changed();
            }
        }
    }
    if !tip.is_empty() && resp.hovered() {
        super::hint::set(ui.ctx(), tip, super::hint::Caps::NONE, false, |b| {
            if let Some(i) = hover {
                b.push_str(&match labels[i] {
                    Src::Key(key) => crate::i18n::t(key),
                    Src::Str(w) => w.to_string(),
                });
            }
            Ok(())
        });
    }
    let focused = resp.has_focus();
    with_brush(ui.painter(), |b| {
        b.register(rect, "chips", TOKENS, &[]);
        for (i, (r, l)) in rects.iter().zip(labels).enumerate() {
            let on = i == *sel;
            let fill = if on {
                key_on(&s.t)
            } else if enabled && hover == Some(i) {
                key_hover(&s.t)
            } else {
                s.t.well
            };
            let rr = b.snap_rect(*r);
            b.rrect(rr, s.r(4.0), Fill::Solid(fill));
            let ink = if !enabled {
                s.t.disabled
            } else if on {
                s.t.text
            } else {
                s.t.text_dim
            };
            let _ = text::paint(
                b,
                *r,
                &Text {
                    src: *l,
                    ..Text::new("", Role::Control, ink)
                }
                .align(Align2::CENTER_CENTER)
                .policy(Policy::Elide(Elide::End)),
                s.tk(),
            );
        }
        if focused {
            focus_ring(b, rects[(*sel).min(rects.len() - 1)], s.r(4.0), &s);
        }
    });
    resp
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lit_chip_reads_against_its_word_in_every_theme() {
        for (name, make) in crate::theme::PRESETS {
            let t = make().kit_tokens();
            let on = key_on(&t);
            let c = super::super::color::contrast(t.text, on);
            assert!(c >= 4.5, "{name}: the chosen word on its key at {c:.2}:1");
            let off = super::super::color::contrast(t.text_dim, t.well);
            assert!(
                off >= 4.5,
                "{name}: a choice's word on the well at {off:.2}:1"
            );
        }
    }
}
