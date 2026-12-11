//! Round 48, `rack` (ADR 0187): what the calm rack paints with reads in every theme — a
//! key's words 4.5:1 on all of its face at every *Track colour*, rested, under the pointer
//! and chosen; a row's notes, a kit's hits, a silent channel's, a lit step on its unlit
//! ones, a lane's bars, at 3:1 — for the theme's own hues and a wheel of a user's.

use cantus_ui::kit::appearance::PRESETS;
use cantus_ui::kit::color::{contrast, opaque, Hsl};
use cantus_ui::kit::desk_tokens::{self, Touch, TrackColour};
use cantus_ui::kit::tokens::Tokens;
use egui::Color32;

/// The colours a channel may have: the wheel every 15°, a grey, the theme's families.
fn hues(t: &Tokens) -> Vec<Color32> {
    let mut v: Vec<Color32> = (0..24)
        .map(|i| {
            Hsl {
                h: i as f32 * 15.0,
                s: 0.6,
                l: 0.6,
            }
            .rgb()
        })
        .collect();
    v.push(Color32::from_rgb(0x80, 0x80, 0x80));
    v.extend([
        t.hue_dynamics,
        t.hue_mod,
        t.hue_tone,
        t.hue_space,
        t.hue_source,
        t.hue_output,
    ]);
    v
}

#[test]
fn the_rack_reads_in_every_preset() {
    let mut low = Vec::new();
    let mut checked = 0;
    for (id, make) in PRESETS {
        let t = make().kit_tokens();
        let d = desk_tokens::of(&t);
        let mut need = |what: &str, a: Color32, b: Color32, floor: f32| {
            checked += 1;
            let c = contrast(a, b);
            if c < floor - 0.01 {
                low.push(format!("{id}: {what} {c:.2}:1 ({a:?} on {b:?})"));
            }
        };
        let (panel, hovered) = (opaque(t.panel), opaque(t.strip));
        let rows = [panel, hovered, d.rack_selected, d.playing];
        need("the number", d.rack_number_ink, d.rack_number, 4.5);
        need("a lane's words", d.lane_ink, d.lane, 4.5);
        need("a lane's value", d.lane_text, d.lane, 4.5);
        need("a full bar", d.lane_full, d.lane, 3.0);
        need("a low bar", d.lane_low, d.lane, 3.0);
        need("a lit step", d.step_lit, opaque(t.step_odd), 3.0);
        for (i, r) in rows.into_iter().enumerate() {
            need(
                &format!("a silent note on ground {i}"),
                d.note_muted,
                r,
                3.0,
            );
        }
        for hue in hues(&t) {
            let hue = d.hue(hue);
            let k = d.track(hue);
            for (i, r) in rows.into_iter().chain([k.band]).enumerate() {
                need(&format!("a note on ground {i}"), k.note_row, r, 3.0);
            }
            need("a lit step, its beat tinted", d.step_lit, k.beat, 3.0);
            for off in [opaque(t.step_odd), k.beat] {
                need("a channel's lit step", k.step_lit, off, 3.0);
                need("a silent step", k.step_muted, off, 3.0);
            }
            for level in TrackColour::ALL {
                for pad in [false, true] {
                    for touch in [Touch::Rest, Touch::Hover, Touch::Selected] {
                        let f = d.key_at(hue, level, pad, touch);
                        for (part, ink) in [("name", f.ink), ("count", f.quiet)] {
                            for face in [f.high, f.low] {
                                let what = format!("{part} {level:?} pad {pad} {touch:?}");
                                need(&what, ink, face, 4.5);
                            }
                        }
                    }
                }
            }
        }
    }
    let total = low.len();
    low.truncate(40);
    assert!(total == 0, "{total} of {checked} too low: {low:#?}");
}

/// The chosen row wears no blue of the selection: its own panel, lifted (or sunk, on a
/// light theme), a step past a hovered row's.
#[test]
fn a_chosen_row_is_its_own_colour_lifted_and_parts_from_a_hovered_one() {
    for (id, make) in PRESETS {
        let t = make().kit_tokens();
        let d = desk_tokens::of(&t);
        let l = |c: Color32| cantus_ui::kit::color::luminance(opaque(c));
        let (rest, hover, chosen) = (l(t.panel), l(t.strip), l(d.rack_selected));
        if t.dark {
            assert!(
                chosen > hover && chosen > rest,
                "{id}: {rest} {hover} {chosen}"
            );
        } else {
            assert!(
                chosen < hover && chosen < rest,
                "{id}: {rest} {hover} {chosen}"
            );
        }
        let hue = |c: Color32| Hsl::of(opaque(c));
        let (a, b) = (hue(t.panel), hue(d.rack_selected));
        if a.s > 0.08 && b.s > 0.08 {
            let turn = (a.h - b.h).abs();
            let turn = turn.min(360.0 - turn);
            assert!(turn < 14.0, "{id}: the panel's hue {} became {}", a.h, b.h);
        }
    }
}

/// At 18 % too a chosen key parts from one under the pointer by more than the outline: its
/// face is lighter still.
#[test]
fn a_chosen_key_is_lighter_than_a_hovered_one() {
    for (id, make) in PRESETS {
        let t = make().kit_tokens();
        let d = desk_tokens::of(&t);
        let l = cantus_ui::kit::color::luminance;
        for hue in hues(&t) {
            let hue = d.hue(hue);
            for level in TrackColour::ALL {
                let at = |touch| l(d.key_at(hue, level, false, touch).high);
                let (rest, hover, chosen) =
                    (at(Touch::Rest), at(Touch::Hover), at(Touch::Selected));
                assert!(
                    rest < hover && hover < chosen,
                    "{id} {level:?}: {rest} {hover} {chosen}"
                );
            }
        }
    }
}
