//! Every face's inks hold on what they are read on, in each room and between the two dark
//! ones: text 4.5:1, marks and traces 3:1 (WCAG 2.2's bars, as `docs/round51/faces/
//! contrast.md` measured on the boards).

use super::super::super::color::{contrast, mix};
use super::*;
use egui::Color32;

/// `ink` over `ground`, at least `bar`.
fn holds(face: &str, room: &str, what: &str, ink: Color32, ground: Color32, bar: f32) {
    let c = contrast(ink, ground);
    assert!(
        c >= bar,
        "{face} {room}: {what} reads {c:.2}:1 (needs {bar}:1) — {ink:?} on {ground:?}"
    );
}

/// The rooms of a face, and the dark ones mixed half-way.
fn rooms<P, I>(all: &[P; 3], between: impl Fn(&P, &P, f32, bool) -> I) -> Vec<(&'static str, I)> {
    vec![
        ("slate", between(&all[0], &all[0], 0.0, false)),
        ("half-night", between(&all[0], &all[1], 0.5, false)),
        ("night", between(&all[1], &all[1], 0.0, false)),
        ("paper", between(&all[2], &all[2], 0.0, true)),
    ]
}

#[test]
fn tremor_inks_hold() {
    for (room, p) in rooms(&TREMOR_ROOMS, TremorPal::between) {
        let f = "tremor";
        // The rear row lies on the covering under a veil.
        let rear = mix(p.tolex, p.rear, p.rear_a);
        let plate = mix(p.plate_t, p.plate, 0.5);
        for (what, ink, ground) in [
            ("value in its well", p.ink, p.well),
            ("label on the plate", p.label, plate),
            ("label on the plate's top", p.label, p.plate_t),
            ("label on the plate's foot", p.label, p.plate),
            ("label in the rear row", p.label, rear),
            ("dim words in the rear row", p.dim, rear),
            ("dim unit in its well", p.dim, p.well),
            ("dim words on the plate", p.dim, plate),
            ("chosen clock on its key", p.acc_t, p.rock_on0),
            ("chosen clock, foot", p.acc_t, p.rock_on1),
            ("clock not chosen", p.dim, p.rock_off1),
            ("chart's words", p.chart_ink, p.paper),
            ("chart's words, foot", p.chart_ink, p.paper2),
            ("chart's dim words", p.chart_dim, p.paper2),
            ("chosen mode", p.acc_t, plate),
        ] {
            holds(f, room, what, ink, ground, 4.5);
        }
        for (what, ink, ground) in [
            ("left trace on the paper", p.trace_l, p.paper2),
            ("right trace on the paper", p.trace_r, p.paper2),
            ("dial marks on the plate", p.mark, plate),
            ("dial marks in the rear row", p.mark, rear),
            ("shape not chosen", p.label, p.btn1),
            ("shape chosen", p.acc_t, p.btn_on),
        ] {
            holds(f, room, what, ink, ground, 3.0);
        }
    }
}

#[test]
fn tonsor_inks_hold() {
    for (room, p) in rooms(&TONSOR_ROOMS, TonsorPal::between) {
        let f = "tonsor";
        let weave = p.carbon1;
        let seg = mix(p.card, p.seg_mix, p.seg_mix_a);
        for (what, ink, ground) in [
            ("label on the card", p.label, p.card),
            ("dim words on the card", p.dim, p.card),
            ("value in its well", p.ink, p.well),
            ("unit in its well", p.dim, p.well),
            ("lit bat word on the weave", p.acc_t, weave),
            ("dim bat word on the weave", p.dim, weave),
            ("legend title on the weave", p.label, weave),
            ("hot number on the card", p.red_t, p.card),
            ("segment not chosen", p.label, seg),
            ("scope's marks", p.axis, p.scope),
            ("scope's legend", p.scope_ink, p.scope),
            ("ceiling's tag", p.tag_ink, p.tag),
            ("ceiling's name", p.scope_dim, p.tag),
        ] {
            holds(f, room, what, ink, ground, 4.5);
        }
        for (what, ink, ground) in [
            ("knob's arc on the weave", p.acc, weave),
            ("knob's scale on the weave", p.scale, weave),
            ("output on the scope", p.acc_d, p.scope),
            ("ceiling on the scope", p.ceil, p.scope),
        ] {
            holds(f, room, what, ink, ground, 3.0);
        }
    }
}

#[test]
fn impetus_inks_hold() {
    for (room, p) in rooms(&IMPETUS_ROOMS, ImpetusPal::between) {
        let f = "impetus";
        for (what, ink, ground) in [
            ("label on the card", p.label, p.card),
            ("dim words on the card", p.dim, p.card),
            ("value in its well", p.ink, p.well),
            ("attack in its well", p.acc_t, p.well),
            ("sustain in its well", p.sus_t, p.well),
            ("words on the glass", p.g_label, p.glass_b),
            ("dim words on the glass", p.g_dim, p.glass_b),
            ("band key not chosen", p.label, p.btn1),
            ("band key chosen", p.lamp_ink, p.acc_d),
        ] {
            holds(f, room, what, ink, ground, 4.5);
        }
        for (what, ink, ground) in [
            ("scale on the card", p.scale, p.card),
            ("output on the glass", p.acc_d, p.glass_b),
            ("cut on the glass", p.sus_d, p.glass_b),
        ] {
            holds(f, room, what, ink, ground, 3.0);
        }
    }
}
