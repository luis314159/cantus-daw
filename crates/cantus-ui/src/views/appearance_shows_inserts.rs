//! r47:inserts — the live previews of Settings ▸ Appearance's two insert-panel rows (ADR 0181
//! §6): how many insert slots the panel shows, and how the selected strip's input row is laid
//! out. Each is drawn as the panel draws it, with the panel's own pieces (the row's layout
//! `parts_in`, its pickup and clock glyphs, the inspector's field, the kit's segmented
//! control), on a lead vocal recording from «In 1 · Mic/Line 1» with three inserts.

use crate::i18n::t;
use crate::kit::text::Src;
use crate::kit::{with_brush, Brush, Fill, State, Style};
use crate::views::input_well::row::{self, RowLook};
use crate::views::inspector::look::{self as ilook, Lead};
use crate::views::mixer::look::{self, Pal, W};
use crate::views::mixer_inserts::Slots;
use egui::{pos2, vec2, Align2, Painter, Rect};

/// The input row's tiles: as wide as the panel's row, tall enough for its three lines.
pub const ROW: egui::Vec2 = egui::vec2(240.0, 84.0);
/// The slots' tiles: the usual width, tall enough for five rows of words that never touch.
pub const SLOTS: egui::Vec2 = egui::vec2(164.0, 96.0);

/// The demo chain's inserts.
const CHAIN: [&str; 3] = ["EQ", "Compressor", "De-esser"];

/// A word at `x`, its baseline at `y`.
#[allow(clippy::too_many_arguments)]
fn say(
    b: &mut Brush,
    s: &Style,
    words: &str,
    x: f32,
    y: f32,
    align: Align2,
    w: f32,
    ink: egui::Color32,
) {
    let _ = look::say(b, s, words, x, y, align, w, 11.0, W::Regular, ink);
}

/// The panel's slots under `choice`: three inserts, then the empty slots it shows — one
/// (*Grow*), or up to ten (*Ten*) — each a row as the panel draws it, in small; or, the chain
/// only in the inspector, the panel's one row saying so (*Inspector*).
pub fn insert_slots(p: &Painter, r: Rect, s: &Style, choice: Slots) {
    with_brush(p, |b| {
        let pal = Pal::of(s);
        let k = s.k;
        b.rect(r, Fill::Solid(pal.base));
        if choice == Slots::Inspector {
            let pad = 4.0 * k;
            let rh = (r.height() - pad * 2.0) / 5.0;
            let row = b.snap_rect(Rect::from_min_size(
                pos2(r.left() + pad, r.top() + pad),
                vec2(r.width() - pad * 2.0, rh - 2.0 * k),
            ));
            b.rrect(row, 2.0 * k, Fill::Solid(pal.well));
            let words = crate::i18n::tf("inserts.in_inspector.many", &[("n", &3)]);
            say(
                b,
                s,
                &words,
                row.left() + 6.0 * k,
                row.center().y + 4.0 * k,
                Align2::LEFT_BOTTOM,
                row.width() - 18.0 * k,
                pal.ink2,
            );
            say(
                b,
                s,
                "›",
                row.right() - 4.0 * k,
                row.center().y + 4.0 * k,
                Align2::RIGHT_BOTTOM,
                10.0 * k,
                pal.ink2,
            );
            return;
        }
        let shown = choice.shown(CHAIN.len());
        // Two columns of five: the whole of *Ten* fits the tile; *Grow* fills the first.
        let (cols, per) = (2usize, 5usize);
        let pad = 4.0 * k;
        let cw = (r.width() - pad * (cols as f32 + 1.0)) / cols as f32;
        let rh = (r.height() - pad * 2.0) / per as f32;
        for i in 0..shown.min(cols * per) {
            let (c, j) = (i / per, i % per);
            let slot = Rect::from_min_size(
                pos2(
                    r.left() + pad + c as f32 * (cw + pad),
                    r.top() + pad + j as f32 * rh,
                ),
                vec2(cw, rh - 2.0 * k),
            );
            let slot = b.snap_rect(slot);
            match CHAIN.get(i) {
                Some(name) => {
                    b.rrect(slot, 2.0 * k, Fill::Solid(pal.surface));
                    // The lamp, lit.
                    b.circle(
                        pos2(slot.left() + 6.0 * k, slot.center().y),
                        2.2 * k,
                        Fill::Solid(pal.accent),
                    );
                    say(
                        b,
                        s,
                        name,
                        slot.left() + 12.0 * k,
                        slot.center().y + 4.0 * k,
                        Align2::LEFT_BOTTOM,
                        slot.width() - 14.0 * k,
                        pal.ink1,
                    );
                }
                None => {
                    b.rrect(slot, 2.0 * k, Fill::Solid(pal.well));
                    if i == CHAIN.len() {
                        say(
                            b,
                            s,
                            "+",
                            slot.left() + 6.0 * k,
                            slot.center().y + 4.0 * k,
                            Align2::LEFT_BOTTOM,
                            slot.width() - 8.0 * k,
                            pal.ink3,
                        );
                    }
                }
            }
        }
    });
}

/// The input row under `choice`: the pickup after the effects, «In 1» with its channel's name
/// where the look has room, the clock at 5.0 ms (the compressor's look-ahead).
pub fn input_row(p: &Painter, r: Rect, s: &Style, choice: RowLook) {
    with_brush(p, |b| {
        let pal = Pal::of(s);
        let k = s.k;
        b.rect(r, Fill::Solid(pal.base));
        let h = row::height(choice) * k;
        let rr = Rect::from_min_size(
            pos2(r.left() + 6.0 * k, r.center().y - h * 0.5),
            vec2(r.width() - 12.0 * k, h),
        );
        let parts = row::parts_in(rr, s, choice);
        let st = State::default();
        // The pickup.
        match choice {
            RowLook::Compact => {
                ilook::field(b, s, parts.pickup, st, Lead::None, "", "", false);
                row::pickup_glyph(b, s, parts.pickup.shrink(3.0 * k), true, pal.ink2, pal.ink1);
            }
            RowLook::Lines => {
                ilook::field(b, s, parts.pickup, st, Lead::None, "", "", false);
                let g = Rect::from_min_size(
                    parts.pickup.min,
                    vec2(parts.pickup.height() * 1.3, parts.pickup.height()),
                );
                row::pickup_glyph(b, s, g.shrink(3.0 * k), true, pal.ink2, pal.ink1);
                say(
                    b,
                    s,
                    &t("input_well.pickup.post"),
                    g.right(),
                    parts.pickup.center().y + 4.0,
                    Align2::LEFT_BOTTOM,
                    (parts.pickup.right() - g.right() - 6.0 * k).max(4.0),
                    pal.ink1,
                );
            }
            RowLook::Labelled => {
                if let Some(l) = parts.take_label {
                    label(b, s, l, &t("input_well.take"), &pal);
                }
                let words = [
                    Src::Key("input_well.take.dry"),
                    Src::Key("input_well.take.wet"),
                ];
                crate::kit::segmented::paint(b, parts.pickup, s, st, &words, 1, None);
            }
        }
        // The input.
        let detail = if choice == RowLook::Compact {
            String::new()
        } else {
            "Mic/Line 1".to_string()
        };
        let value = format!("{} 1", t("rec.in"));
        ilook::field(
            b,
            s,
            parts.field,
            st,
            Lead::Mixer(crate::kit::glyph_mixer::MGlyph::Into),
            &value,
            &detail,
            true,
        );
        // The clock.
        let inset = if choice == RowLook::Compact {
            0.0
        } else {
            ilook::field(b, s, parts.clock, st, Lead::None, "", "", false);
            if let Some(l) = parts.clock_label {
                label(b, s, l, &t("input_well.latency"), &pal);
            }
            4.0 * k
        };
        let cy = parts.clock.center().y;
        let gx = parts.clock.left() + 8.0 * k + inset;
        row::clock_glyph(b, s, pos2(gx, cy), 5.5 * k, pal.auto);
        if choice == RowLook::Lines {
            say(
                b,
                s,
                &t("input_well.latency"),
                gx + 9.0 * k,
                cy + 4.0,
                Align2::LEFT_BOTTOM,
                (parts.clock.width() - 60.0 * k).max(4.0),
                pal.ink2,
            );
        }
        say(
            b,
            s,
            "5.0 ms",
            parts.clock.right() - inset * 2.0,
            cy + 4.0,
            Align2::RIGHT_BOTTOM,
            parts.clock.width() - 18.0 * k,
            pal.ink1,
        );
    });
}

/// A line's word in the labelled look's column, as the panel's.
fn label(b: &mut Brush, s: &Style, r: Rect, word: &str, pal: &Pal) {
    say(
        b,
        s,
        word,
        r.left() + 4.0 * s.k,
        r.center().y + 4.0,
        Align2::LEFT_BOTTOM,
        r.width() - 4.0 * s.k,
        pal.ink3,
    );
}
