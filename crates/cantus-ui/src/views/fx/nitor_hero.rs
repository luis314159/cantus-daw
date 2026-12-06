//! Nitor's one knob as the hero (round 45, `looks`, ADR 0177 §3; the owner's answer to the
//! FL study, item 6: *yes, configurable*). Soundgoodizer's knob and its ring span about 72 %
//! of its face; Nitor's *Amount* was 96 pt in a 1 630-pt face, smaller than the four zone
//! words round it. Here it is 170 pt (less only where the corona's ring is tighter): a dark
//! machined cap with fine turned rings, a pointer, and round it a ring of 32 segments that
//! light from Nitor's dawn rose to its sun gold as the amount rises; the value under it in
//! the rose, its name under that. The zones, the ticks and their words are the corona's,
//! untouched. The original dial stays a choice (Settings ▸ Appearance ▸ *Nitor's knob*).
//!
//! The knob is the `amount` parameter as every cell is: a drag (Shift fine) is one undo step,
//! a double-click puts the default back, the arrows step it with the focus on it, and its
//! menu automates, modulates or learns it (`controls::stepped_offer`).

use super::corona::{self, Parts};
use crate::kit::color::{mix, shade, with_alpha};
use crate::kit::text::{self, Policy, Role, Text};
use crate::kit::{Brush, Fill, State, Style};
use crate::views::fx::host::FxHost;
use egui::{pos2, vec2, Align2, Pos2, Rect, Sense, Ui, Vec2};

/// The knob's whole diameter at 100 % (the owner's mock-up).
pub const SIDE: f32 = 170.0;
/// The ring's segments.
pub const SEGMENTS: usize = 32;
/// Points of drag for the whole travel.
const TRAVEL: f32 = 300.0;

/// Whether Nitor shows its hero knob (Settings ▸ Appearance ▸ *Nitor's knob*).
pub fn hero() -> bool {
    crate::views::owner_look_more::nitor_knob() == crate::views::owner_look_more::NitorKnob::Hero
}

/// The hero's geometry in the corona: its centre, its outer radius (the segments' outer
/// end), the cap's radius; held inside the zones' ring.
pub fn geometry(p: &Parts, k: f32) -> (Pos2, f32, f32) {
    let outer = (SIDE * 0.5 * k).min(p.ring - 10.0 * k).max(40.0 * k);
    let cap = outer - 20.0 * k * (outer / (SIDE * 0.5 * k)).min(1.0);
    (p.sun, outer, cap)
}

/// The knob: its gestures on `amount`, then its picture. `s` is the unit's worn style.
pub fn show(host: &mut dyn FxHost, ui: &mut Ui, s: &Style, p: &Parts) {
    let k = s.k;
    let (c, outer, cap) = geometry(p, k);
    let hit = Rect::from_center_size(c, Vec2::splat(outer * 2.0));
    let resp = ui.interact(hit, ui.id().with("nitor.hero"), Sense::click_and_drag());
    let spec = host.spec();
    let Some(info) = spec.kind.param("amount") else {
        return;
    };
    let (min, max, default) = (info.min, info.max, info.default);
    let now = spec.get("amount").clamp(min, max);
    let span = (max - min).max(1e-6);
    let name = super::super::frame::tr("fx.nitor.amount");
    let learnt = super::super::controls::stepped_offer(ui, s, host, "amount", name, &resp);
    let fine = if ui.input(|i| i.modifiers.shift) {
        0.1
    } else {
        1.0
    };
    let mut v = now;
    if resp.dragged() && !learnt {
        let d = resp.drag_delta();
        v += (d.x - d.y) * fine / TRAVEL * span;
    }
    if resp.has_focus() {
        let step = ui.input(|i| {
            i32::from(i.key_pressed(egui::Key::ArrowUp) || i.key_pressed(egui::Key::ArrowRight))
                - i32::from(
                    i.key_pressed(egui::Key::ArrowDown) || i.key_pressed(egui::Key::ArrowLeft),
                )
        });
        v += step as f32 * 0.01 * span * fine;
    }
    if resp.double_clicked() {
        v = default;
    }
    let v = v.clamp(min, max);
    if (v - now).abs() > f32::EPSILON {
        host.set("amount", v, Some("amount"));
        if !resp.dragged() {
            host.end_gesture();
        }
    }
    if resp.drag_stopped() {
        host.end_gesture();
    }
    let st = State::of(&resp, false);
    if st.hovered {
        crate::kit::hint::set_text(ui.ctx(), name, &percent(v), crate::kit::hint::Caps::PARAM);
    }
    crate::kit::with_brush(&ui.painter_at(p.glass), |b| {
        paint(b, s, c, outer, cap, (v - min) / span, st);
        words(b, s, c, outer, v, name);
    });
}

fn percent(v: f32) -> String {
    format!("{:.0} %", v * 100.0)
}

/// The cap, its turned rings and pointer, and the ring of segments, `pos` the amount's
/// place in its travel (0…1).
pub fn paint(b: &mut Brush, s: &Style, c: Pos2, outer: f32, cap: f32, pos: f32, st: State) {
    let k = s.k;
    let (ink, gold, rose) = corona::voices(&super::sun_style(s));
    let pos = pos.clamp(0.0, 1.0);
    // The segments: from the travel's start to its end, each a short radial bar.
    let (a0, a1) = (crate::kit::knob::angle(0.0), crate::kit::knob::angle(1.0));
    let inner = cap + 7.0 * k;
    let lit_to = (pos * SEGMENTS as f32).round() as usize;
    for i in 0..SEGMENTS {
        let t = i as f32 / (SEGMENTS - 1) as f32;
        let a = a0 + (a1 - a0) * t;
        let dir = Vec2::angled(a);
        let w = (3.2 * k).max(1.5);
        if i < lit_to {
            let col = mix(rose, gold, t);
            crate::kit::light::glow(b, c + dir * (0.5 * (inner + outer)), 7.0 * k, col, 0.35);
            b.segment(c + dir * inner, c + dir * outer, w, col, true);
        } else {
            b.segment(
                c + dir * inner,
                c + dir * outer,
                w,
                with_alpha(ink.dim, 0.28),
                true,
            );
        }
    }
    // The cap: a socket shadow, a dark machined body lit from above, fine turned rings.
    let body = mix(ink.ground, ink.dim, 0.10);
    b.circle(
        c + vec2(0.0, 3.0 * k),
        cap + 2.0 * k,
        Fill::Solid(with_alpha(shade(ink.ground, -0.3), 0.6)),
    );
    b.circle(c, cap, Fill::V(shade(body, 0.10), shade(body, -0.06)));
    let mut r = cap * 0.92;
    while r > cap * 0.18 {
        b.circle_stroke(c, r, (0.6 * k).max(0.5), with_alpha(ink.dim, 0.07));
        r -= 5.0 * k;
    }
    b.circle_stroke(c, cap, (1.0 * k).max(0.8), with_alpha(ink.dim, 0.30));
    if st.hovered || st.active {
        b.circle(c, cap, Fill::Solid(with_alpha(ink.text, 0.04)));
    }
    // The pointer.
    let dir = Vec2::angled(crate::kit::knob::angle(pos));
    b.segment(
        c + dir * cap * 0.30,
        c + dir * cap * 0.86,
        (3.0 * k).max(1.5),
        ink.text,
        true,
    );
    if st.focused {
        b.circle_stroke(c, outer + 3.0 * k, 1.5 * k, s.t.focus);
    }
}

/// The value in the rose under the knob, its name under it.
fn words(b: &mut Brush, s: &Style, c: Pos2, outer: f32, v: f32, name: &str) {
    let k = s.k;
    let (ink, _gold, rose) = corona::voices(&super::sun_style(s));
    let rose = crate::kit::color::ensure_contrast(rose, ink.ground, 4.5);
    let value =
        Rect::from_center_size(pos2(c.x, c.y + outer + 20.0 * k), vec2(160.0 * k, 30.0 * k));
    let _ = text::paint(
        b,
        value,
        &Text::new(&percent(v), Role::Title, rose).align(Align2::CENTER_CENTER),
        s.tk() * 1.5,
    );
    let label = Rect::from_center_size(
        pos2(c.x, value.bottom() + 9.0 * k),
        vec2(160.0 * k, 18.0 * k),
    );
    let _ = text::paint(
        b,
        label,
        &Text::new(name, Role::Label, ink.dim)
            .align(Align2::CENTER_CENTER)
            .policy(Policy::Abbreviate),
        s.tk(),
    );
}
