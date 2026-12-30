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
        // The rear plate lies on the covering under a veil.
        let rear = mix(p.tolex0, p.rear, 0.88);
        let off = if p.light { p.label } else { p.dim };
        for (what, ink, ground) in [
            ("label on the plate's top", p.label, p.plate0),
            ("label on the plate's foot", p.label, p.plate1),
            ("dim words on the plate's top", p.dim, p.plate0),
            ("dim words on the plate's foot", p.dim, p.plate1),
            ("chosen mode", p.acc_t, p.plate0),
            ("value in its well", p.ink, p.well),
            ("dim unit in its well", p.dim, p.well),
            ("label on the rear plate", p.label, rear),
            ("dim words on the rear plate", p.dim, rear),
            ("clock not chosen", off, p.rock0),
            ("clock not chosen, foot", off, p.rock1),
            ("chosen clock on its key", p.acc_t, p.rock_on0),
            ("chosen clock, foot", p.acc_t, p.rock_on1),
            ("chart's words", p.chart_ink, p.paper1),
            ("chart's dim words", p.chart_dim, p.paper1),
        ] {
            holds(f, room, what, ink, ground, 4.5);
        }
        for (what, ink, ground) in [
            ("left trace on the paper", p.trace_l, p.paper1),
            ("right trace on the paper", p.trace_r, p.paper1),
            ("value's arc on the plate", p.acc, p.plate0),
            ("dial marks on the plate", p.mark, p.plate0),
            ("dial marks not in use", p.mark_dim, rear),
            ("shape not chosen", p.label, p.btn0),
            ("shape chosen", p.acc_t, p.btn_on),
        ] {
            holds(f, room, what, ink, ground, 3.0);
        }
        // An arc not in use: seen, and clearly not the lit one.
        holds(f, room, "arc not in use", p.arc_dim, rear, 2.0);
    }
}

#[test]
fn tonsor_inks_hold() {
    for (room, p) in rooms(&TONSOR_ROOMS, TonsorPal::between) {
        let f = "tonsor";
        // The weave where it takes most from its words, and the card in its light.
        let weave = if p.light { p.carbon1 } else { p.carbon2 };
        let card = mix(p.card, p.white, 0.05);
        for (what, ink, ground) in [
            ("label on the weave", p.label, weave),
            ("dim word on the weave", p.dim, weave),
            ("chosen word on the weave", p.acc_t, weave),
            ("scale on the weave", p.scale, weave),
            ("label on the card", p.label, card),
            ("dim words on the card", p.dim, card),
            ("number on the card", p.ink, card),
            ("the cut on the card", p.red_t, card),
            ("value in its well", p.ink, p.well),
            ("unit in its well", p.dim, p.well),
            ("part not chosen", p.label, p.well),
            ("scope's figures", p.axis, p.scope_t),
            ("scope's legend", p.s_ink, p.scope_t),
            ("the strip's name", p.cut_ink, p.scope_t),
            ("the ceiling's name", p.steel, p.scope_t),
            ("the ceiling's value", p.handle_ink, p.handle2),
            ("the ceiling's unit", p.handle_unit, p.handle2),
            ("the difference's tag", p.badge_ink, p.badge),
            ("the key", p.label, p.btn0),
            ("the key lit", p.lit_ink, p.orange),
        ] {
            holds(f, room, what, ink, ground, 4.5);
        }
        for (what, ink, ground) in [
            ("knob's arc on the weave", p.acc, weave),
            ("box on the weave", mix(p.base, p.legend, p.leg), weave),
            ("output on the scope", p.orange, p.scope_t),
            ("what was taken on the scope", p.red, p.scope_t),
            ("input on the scope", p.in_line, p.scope_t),
            ("blade on the scope", p.steel, p.scope_t),
        ] {
            holds(f, room, what, ink, ground, 3.0);
        }
    }
}

#[test]
fn impetus_inks_hold() {
    for (room, p) in rooms(&IMPETUS_ROOMS, ImpetusPal::between) {
        let f = "impetus";
        // The plate where its light makes it palest, and the lit key where it is darkest.
        let plate = mix(p.plate, p.white, 0.05);
        let key = mix(p.lime, p.black, 0.14);
        for (what, ink, ground) in [
            ("label on the plate", p.label, plate),
            ("dim words on the plate", p.dim, plate),
            ("scale on the plate", p.scale, plate),
            ("value in its well", p.ink, p.well),
            ("unit in its well", p.dim, p.well),
            ("what adds in its well", p.acc_t, p.well),
            ("what takes in its well", p.sus_t, p.well),
            ("the key", p.label, p.btn0),
            ("the key lit", p.lit_ink, key),
            ("words on the glass", p.g_dim, p.glass_t),
            ("figures on the glass", p.g_ink, p.glass_t),
            ("the legend on the glass", p.legend, p.glass_t),
            ("what adds on the glass", p.lime, p.glass_t),
            ("what takes on the glass", p.violet, p.glass_t),
            ("the difference's tag", p.badge_ink, p.badge),
        ] {
            holds(f, room, what, ink, ground, 4.5);
        }
        for (what, ink, ground) in [
            ("scale out of use on the plate", p.scale_dim, plate),
            ("the arc that adds on the plate", p.acc, plate),
            ("the arc that takes on the plate", p.sus, plate),
            (
                "the input's body on the glass",
                mix(p.glass_t, p.body, 0.70),
                p.glass_t,
            ),
            ("the input's edge on the glass", p.in_line, p.glass_t),
            ("the gain's zero on the glass", p.zero, p.glass_t),
        ] {
            holds(f, room, what, ink, ground, 3.0);
        }
    }
}

#[test]
fn vibrans_inks_hold() {
    for (room, p) in rooms(&VIBRANS_ROOMS, VibransPal::between) {
        let f = "vibrans";
        // The card where its light makes it palest, the LCD where its lamp is.
        let card = mix(p.card, p.white, 0.05);
        let pane = if p.light {
            p.lcd0
        } else {
            mix(p.lcd0, p.lamp, 0.16)
        };
        for (what, ink, ground) in [
            ("card title", p.label, card),
            ("dim words on the card", p.dim, card),
            ("label on the lower glass", p.label, p.gl0),
            ("label at the glass's foot", p.label, p.gl1),
            ("Depth's name", p.ink, p.gl0),
            ("scale on the lower glass", p.scale, p.gl0),
            ("scale at the glass's foot", p.scale, p.gl1),
            ("value in its well", p.ink, p.well),
            ("unit in its well", p.dim, p.well),
            ("the LCD's axis words", p.ax, pane),
            ("the LCD's axis words at its foot", p.ax, p.lcd1),
            ("a measure on the LCD", p.l_ink, pane),
            ("chosen key", p.on_ink, p.on0),
            ("chosen key's foot", p.on_ink, p.on1),
            ("key not chosen", p.label, p.btn0),
            ("key not chosen, its foot", p.label, p.btn1),
        ] {
            holds(f, room, what, ink, ground, 4.5);
        }
        for (what, ink, ground) in [
            ("left trace", p.wave, pane),
            ("right trace", p.wave2, pane),
            ("left trace at the LCD's foot", p.wave, p.lcd1),
            ("right trace at the LCD's foot", p.wave2, p.lcd1),
            ("the dry note", p.l_ink, p.lcd1),
            ("ring arc on the glass", p.acc, p.gl0),
            ("ring arc on its track", p.acc, p.track),
        ] {
            holds(f, room, what, ink, ground, 3.0);
        }
        // Left and right are told apart by hue, not only by weight.
        let hue = |c: Color32| {
            let (r, g, b) = (c.r() as f32, c.g() as f32, c.b() as f32);
            let (mx, mn) = (r.max(g).max(b), r.min(g).min(b));
            let d = (mx - mn).max(1e-3);
            let h = if mx == r {
                ((g - b) / d).rem_euclid(6.0)
            } else if mx == g {
                (b - r) / d + 2.0
            } else {
                (r - g) / d + 4.0
            };
            h * 60.0
        };
        let dh = (hue(p.wave) - hue(p.wave2)).abs();
        let dh = dh.min(360.0 - dh);
        assert!(
            dh >= 90.0,
            "vibrans {room}: left and right only {dh:.0}° apart in hue"
        );
    }
}

#[test]
fn fluctus_inks_hold() {
    for (room, p) in rooms(&FLUCTUS_ROOMS, FluctusPal::between) {
        let f = "fluctus";
        // A card is lightest at its head, under its names; the glass at its head too.
        let card = mix(p.card, p.white, 0.055);
        let lit = mix(p.acc, p.white, if p.light { 0.05 } else { 0.16 });
        for (what, ink, ground) in [
            ("name on a card", p.label, card),
            ("dim words on a card", p.dim, card),
            ("name on a card's foot", p.label, p.card),
            ("key in its rail, the strip's words", p.label, p.ground),
            ("dim word in the strip", p.dim, p.ground),
            ("value in its well", p.ink, p.well),
            ("unit in its well", p.dim, p.well),
            ("key lit", p.on_ink, lit),
            ("save's word", p.btn_ink, p.btn0),
            ("glass's dim words", p.g_dim, p.gl_t),
            ("glass's words", p.g_label, p.gl_t),
            ("beat's mark and word", p.g_ink, p.gl_b),
            ("floor's word", p.pink, p.gl_b),
            ("key in the glass's rail", p.g_label, p.rail),
            ("key lit on the glass", p.disc_ink, p.pink),
            ("chosen point's number", p.disc_ink, p.white),
        ] {
            holds(f, room, what, ink, ground, 4.5);
        }
        for (what, ink, ground) in [
            ("save's sign", p.acc_t, p.btn0),
            ("value ring on a card", p.acc, card),
            ("chosen tile's ring", p.acc, card),
            ("curve on the glass", p.pink, p.gl_t),
            ("sound before on the glass", p.before_line, p.gl_t),
            ("head on the glass", p.cyan, p.gl_t),
            ("tile's line on its glass", p.tile_line, p.gl_t),
        ] {
            holds(f, room, what, ink, ground, 3.0);
        }
        let least = if p.light { 2.6 } else { 3.0 };
        holds(f, room, "value ring on its track", p.acc, p.track, least);
        let sound = mix(p.gl_t, p.pink, 0.5);
        holds(f, room, "curve on its sound", p.pink, sound, 2.0);
    }
}

#[test]
fn delay_inks_hold() {
    for (room, p) in rooms(&DELAY_ROOMS, DelayPal::between) {
        let f = "delay";
        // Where the plate and a key are lightest under their words.
        let plate = mix(p.plate, p.white, 0.05);
        let key = mix(p.key, p.white, 0.10);
        let skirt = mix(p.skirt, p.white, 0.26);
        let paddle = mix(p.paddle0, p.paddle1, 0.5);
        for (what, ink, ground) in [
            ("label on the plate", p.label, plate),
            ("section on the plate", p.engrave, plate),
            ("scale on the plate", p.scale, plate),
            ("chosen value on the plate", p.acc_t, plate),
            ("tempo on the plate", p.dim, plate),
            ("value in its well", p.ink, p.well),
            ("unit in its well", p.dim, p.well),
            ("feel on its key", p.label, key),
            ("time on its key", mix(p.dim, p.label, 0.45), key),
            ("chosen feel", p.key_on, p.acc),
            ("rocker lit", p.rock_lit, paddle),
            ("rocker dim", p.rock_dim, p.rock),
            ("screen words", p.ph_ink, p.glass_hi),
            ("screen dim words", p.ph_dim, p.glass_hi),
        ] {
            holds(f, room, what, ink, ground, 4.5);
        }
        for (what, ink, ground) in [
            ("value arc on the plate", p.acc, plate),
            ("index on the skirt", p.index, skirt),
            ("lows on the screen", p.rust, p.glass_hi),
            ("4 kHz on the screen", p.coral, p.glass_hi),
            ("8 kHz on the screen", p.hot, p.glass_hi),
            ("the input on the oxide", p.heard, p.oxide0),
            ("written back on the oxide", p.back, p.oxide0),
        ] {
            holds(f, room, what, ink, ground, 3.0);
        }
    }
}

#[test]
fn halitus_inks_hold() {
    for (room, p) in rooms(&HALITUS_ROOMS, HalitusPal::between) {
        let f = "halitus";
        // The curtain under the read-out, where it is brightest: its lit pleats under the
        // falloff behind the words; and the chart's ground over it.
        let pleat = mix(p.black, crate::kit::color::sheet_rgb(0x8a, 0x10, 0x10), 0.6);
        let ground = mix(pleat, p.black, 0.34);
        for (what, ink, ground) in [
            ("a card's name", p.title, p.top),
            ("words on a card's top", p.text, p.top),
            ("words on a card", p.text, p.panel),
            ("dim words on a card", p.dim, p.panel),
            ("value in its well", p.text, p.well),
            ("unit in its well", p.unit, p.well),
            ("words in a display", p.text, p.glass),
            ("dim words in a display", p.dim, p.glass),
            ("the chosen", p.title, p.on),
            ("a tile's range", p.text, p.on),
            ("a tile not chosen", p.text, p.well),
            ("its range", p.dim, p.well),
            ("the note", p.big, pleat),
            ("the note written", p.said, pleat),
            ("the dynamic", p.soft, pleat),
            ("a hand's name", p.said, ground),
        ] {
            holds(f, room, what, ink, ground, 4.5);
        }
        for (what, ink, ground) in [
            ("card's tick", p.tick, p.top),
            ("value arc on a card", p.accent, p.panel),
            ("knob's scale on a card", p.track, p.panel),
            ("knob's index on its cap", p.pointer, p.cap_hi),
            ("curve in a display", p.accent, p.glass),
            ("the breath in the reed's glass", p.ice, p.glass),
            ("the dynamic in the hairpin", p.ice, p.well),
            ("the hairpin's outline", p.track, p.panel),
            (
                "the range over the keys",
                if p.light { p.accent } else { p.trim },
                p.chrome,
            ),
            ("a source's mark", p.src_ctl, p.well),
            ("a key not held in the chart", p.ivory, ground),
            ("a key held in the chart", p.lit, ground),
            ("the mark on a held key", p.lit, p.bore),
        ] {
            holds(f, room, what, ink, ground, 3.0);
        }
    }
}
