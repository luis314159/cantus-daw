//! The insert row's mix knob (round 45, `looks`, ADR 0177 §1; the owner's answer to the FL
//! study, item 2: *"configurable, on by default; the arc only when the mix is not 100 %"*).
//!
//! FL's effect slots carry a 26-px mix knob beside their lamp: one drag changes an effect's
//! dry/wet. Cantus's rows had the mix behind ▸ in the mini view (two clicks and a drag).
//! The knob sits before the lamp in the inspector's insert rows and in the insert panel;
//! at 100 % it is a plain cap with its pointer at the top of its travel — no arc, no
//! figure, the default as silent as FL keeps it; off 100 % its arc runs from the start of
//! the travel to the value in the accent and the value is written beside it (*60 %*).
//!
//! One drag is one undo step (`SetEffectMix` merged on the mix's own key, as the mini
//! view's row merges it); a double-click puts 100 % back; Shift drags finely; the arrows
//! step it with the focus on it. It is learnable as the mini view's row is (`EffectMix`).

use crate::kit::color::{mix as blend, with_alpha};
use crate::kit::{Brush, State, Style};
use egui::{Color32, Pos2, Rect, Response, Sense, Ui, Vec2};

/// The knob's side at 100 % (the owner's mock-up: 20 px before the lamp).
pub const SIDE: f32 = 20.0;
/// How far a drag moves it across its travel (points for 0…1).
const TRAVEL: f32 = 160.0;
/// Shift's share of that.
const FINE: f32 = 0.1;

/// Whether the rows carry the knob (Settings ▸ Appearance ▸ *Mix knob on inserts*).
pub fn shown() -> bool {
    crate::views::owner_look_more::insert_mix() == crate::views::owner_look_more::InsertMix::Knob
}

/// Whether the mix is off 100 % enough to show its arc and its figure.
pub fn off_full(mix: f32) -> bool {
    mix < 0.9995
}

/// The knob's hit area round `c` (a little larger than its cap, as the lamp's is).
pub fn interact(ui: &Ui, id: egui::Id, c: Pos2, k: f32) -> Response {
    let r = Rect::from_center_size(c, Vec2::splat((SIDE + 2.0) * k));
    DRAWN.with(|d| {
        let mut d = d.borrow_mut();
        d.retain(|(x, _)| *x != id);
        d.push((id, r));
        if d.len() > 64 {
            d.remove(0);
        }
    });
    ui.interact(r, id, Sense::click_and_drag())
}

thread_local! {
    /// Where the knobs were laid out lately, by their ids: the tests' pointer finds them.
    static DRAWN: std::cell::RefCell<Vec<(egui::Id, Rect)>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Where the knob `id` was laid out last (the inspector's: `("insp-tile-mix", effect)`; the
/// insert panel's: `("mixer-insert-mix", effect)`).
pub fn drawn(id: egui::Id) -> Option<Rect> {
    DRAWN.with(|d| d.borrow().iter().find(|(x, _)| *x == id).map(|(_, r)| *r))
}

/// The mix after this frame's gestures on `resp`, when it moved: a drag (up or right
/// raises it), the arrows with the focus, a double-click back to 100 %.
pub fn gesture(ui: &Ui, resp: &Response, mix: f32) -> Option<f32> {
    let fine = if ui.input(|i| i.modifiers.shift) {
        FINE
    } else {
        1.0
    };
    let mut v = mix;
    if resp.dragged() {
        let d = resp.drag_delta();
        v += (d.x - d.y) * fine / TRAVEL;
    }
    if resp.has_focus() {
        let step = ui.input(|i| {
            i32::from(i.key_pressed(egui::Key::ArrowUp) || i.key_pressed(egui::Key::ArrowRight))
                - i32::from(
                    i.key_pressed(egui::Key::ArrowDown) || i.key_pressed(egui::Key::ArrowLeft),
                )
        });
        v += step as f32 * 0.01 * fine;
    }
    if resp.double_clicked() {
        v = 1.0;
    }
    let v = v.clamp(0.0, 1.0);
    ((v - mix).abs() > f32::EPSILON).then_some(v)
}

/// "60 %" into `b`.
pub fn write(b: &mut String, mix: f32) {
    use std::fmt::Write;
    let _ = write!(b, "{:.0} %", mix * 100.0);
}

/// Paint the knob at `c`, `k` the view's scale: a cap in the row's metal, its pointer, and
/// off 100 % its arc in `accent`. `ground` is the row it sits on (its socket is a step
/// darker). Returns the cap's radius.
#[allow(clippy::too_many_arguments)]
pub fn paint(
    b: &mut Brush,
    s: &Style,
    c: Pos2,
    k: f32,
    mix: f32,
    st: State,
    accent: Color32,
    ground: Color32,
) -> f32 {
    let t = &s.t;
    let r = SIDE * 0.5 * k;
    let grow = if st.hovered || st.active { 1.06 } else { 1.0 };
    let body = r * 0.74 * grow;
    // The socket: the row's ground a step toward the well.
    b.circle(
        c,
        r,
        crate::kit::Fill::Solid(blend(ground, t.well, if t.dark { 0.55 } else { 0.35 })),
    );
    // The travel's groove, faint, so the knob reads as a knob at 100 % too.
    let (a0, a1) = (crate::kit::knob::angle(0.0), crate::kit::knob::angle(1.0));
    let ring = r - 1.4 * k;
    b.arc(c, ring, a0, a1, 1.4 * k, with_alpha(t.text_dim, 0.18), true);
    if off_full(mix) {
        b.arc(
            c,
            ring,
            a0,
            crate::kit::knob::angle(mix),
            1.8 * k,
            crate::kit::color::ensure_contrast(accent, ground, 3.0),
            true,
        );
    }
    // The cap, lit from above as the kit's caps are.
    let (hi, lo) = (t.cap_hi, t.cap_lo);
    b.circle(c, body, crate::kit::Fill::Solid(blend(lo, hi, 0.35)));
    b.circle(
        c - Vec2::new(0.0, body * 0.18),
        body * 0.78,
        crate::kit::Fill::Solid(blend(lo, hi, 0.6)),
    );
    // The pointer: the cap's ink, the accent under the hand.
    let ink = if st.hovered || st.active {
        crate::kit::color::ensure_contrast(accent, t.cap_mid, 3.0)
    } else {
        crate::kit::color::ensure_contrast(t.text, t.cap_mid, 3.0)
    };
    let dir = Vec2::angled(crate::kit::knob::angle(mix));
    b.segment(
        c + dir * body * 0.25,
        c + dir * body * 0.92,
        1.5 * k,
        ink,
        true,
    );
    if st.focused {
        b.circle_stroke(c, r + 1.5 * k, 1.0 * k, t.focus);
    }
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_is_silent_and_anything_less_shows() {
        assert!(!off_full(1.0));
        assert!(off_full(0.99));
        assert!(off_full(0.0));
        let mut b = String::new();
        write(&mut b, 0.6);
        assert_eq!(b, "60 %");
    }

    #[test]
    fn the_knob_is_on_by_default_and_hides_by_choice() {
        assert!(shown());
        crate::views::owner_look_more::with_edit(
            |m| m.insert_mix = crate::views::owner_look_more::InsertMix::Hidden,
            || assert!(!shown()),
        );
    }
}
