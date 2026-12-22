//! Round 48, `desk` (ADR 0184): the desk's tokens, derived from every theme.
//!
//! - The three looks the owner approved land on their approved values, ±2 a channel.
//! - In every preset: words at 4.5:1 and marks at 3:1 on what they are painted on, for the
//!   theme's own families and for a wheel of colours a user may give a track.

use cantus_ui::kit::appearance::PRESETS;
use cantus_ui::kit::color::{contrast, track_mark, Hsl};
use cantus_ui::kit::desk_tokens::{self, Touch, TrackColour};
use cantus_ui::kit::tokens::Tokens;
use egui::Color32;

const APPROVED: &str = include_str!("data/desk_approved.txt");
const LOOKS: [&str; 3] = ["slate_lapis_calm", "slate_lapis_night", "slate_lapis_paper"];

fn preset(id: &str) -> Tokens {
    let (_, make) = PRESETS
        .iter()
        .find(|(k, _)| *k == id)
        .unwrap_or_else(|| panic!("no preset {id}"));
    make().kit_tokens()
}

fn hex(h: &str) -> Color32 {
    let v = u32::from_str_radix(h.trim_start_matches('#'), 16).expect("a colour");
    Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

#[test]
fn the_three_looks_land_on_the_approved_values() {
    let mut off = Vec::new();
    let mut n = 0;
    for line in APPROVED.lines().filter(|l| l.starts_with("desk.")) {
        let cols: Vec<&str> = line.split_whitespace().collect();
        assert_eq!(cols.len(), 4, "{line}");
        n += 1;
        for (look, want) in LOOKS.iter().zip(&cols[1..]) {
            let desk = desk_tokens::of(&preset(look));
            let got = desk
                .named(cols[0])
                .unwrap_or_else(|| panic!("no token {}", cols[0]));
            let want = hex(want);
            let d = [
                got.r().abs_diff(want.r()),
                got.g().abs_diff(want.g()),
                got.b().abs_diff(want.b()),
            ];
            if d.iter().any(|d| *d > 2) {
                off.push(format!("{look} {}: {got:?}, approved {want:?}", cols[0]));
            }
        }
    }
    assert_eq!(n, 215, "every approved token is read");
    assert!(off.is_empty(), "{} off: {off:#?}", off.len());
}

/// Colours a user may give a track, as the views' marks wear them: the wheel every 15°, a
/// grey, and the theme's own families.
fn hues(t: &Tokens) -> Vec<Color32> {
    let mut v: Vec<Color32> = (0..24)
        .map(|i| {
            track_mark(
                Hsl {
                    h: i as f32 * 15.0,
                    s: 0.6,
                    l: 0.6,
                }
                .rgb(),
                t,
            )
        })
        .collect();
    v.push(track_mark(Color32::from_rgb(0x80, 0x80, 0x80), t));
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
fn words_and_marks_read_in_every_preset() {
    let mut low = Vec::new();
    for (id, make) in PRESETS {
        let t = make().kit_tokens();
        let d = desk_tokens::of(&t);
        let mut need = |what: &str, a: Color32, b: Color32, floor: f32| {
            let c = contrast(a, b);
            if c < floor - 0.01 {
                low.push(format!("{id}: {what} {c:.2}:1 ({a:?} on {b:?})"));
            }
        };
        // The calm knob and the plain mini one.
        need("pointer", d.pointer_rest, d.knob_body, 3.0);
        need("pointer hot", d.pointer_hot, d.knob_body, 3.0);
        need("pointer auto", d.pointer_auto, d.knob_body, 3.0);
        need(
            "pointer disabled",
            d.pointer_disabled,
            d.knob_body_disabled,
            3.0,
        );
        need("arc", d.arc, d.plate, 3.0);
        need("arc auto", d.arc_auto, d.plate, 3.0);
        need("modulated", d.modulated, d.plate, 3.0);
        for (body, ptr, hover, ground) in [
            (
                d.mini_panel_body,
                d.mini_panel_pointer,
                d.mini_panel_arc_hover,
                t.panel,
            ),
            (
                d.mini_strip_body,
                d.mini_strip_pointer,
                d.mini_strip_arc_hover,
                t.strip,
            ),
        ] {
            need("mini pointer", ptr, body, 3.0);
            need("mini hover arc", hover, ground, 3.0);
            need("mini arc", d.mini_arc, ground, 3.0);
            need("mini arc auto", d.mini_arc_auto, ground, 3.0);
            need("mini modulated", d.modulated, ground, 3.0);
        }
        // The rack.
        need("rack number", d.rack_number_ink, d.rack_number, 4.5);
        need("lit step", d.step_lit, t.step_odd, 3.0);
        need("lane low", d.lane_low, d.lane, 3.0);
        need("clip muted", d.clip_muted_ink, d.clip_muted_name, 4.5);
        need("note muted", d.clip_muted_note, d.clip_muted_body, 3.0);
        need("auto line", d.clip_auto_line, d.clip_auto_body, 3.0);
        need("auto ink", d.clip_auto_ink, d.clip_auto_body, 4.5);
        // A lit badge's letter.
        need("badge solo letter", d.badge_ink, d.badge_solo, 4.5);
        need("badge auto letter", d.badge_ink, d.badge_auto, 4.5);
        for hue in hues(&t) {
            let x = d.track(hue);
            let h = format!("{hue:?}");
            for level in TrackColour::ALL {
                for touch in [Touch::Rest, Touch::Hover, Touch::Selected] {
                    let f = d.face(Some(hue), level, touch);
                    need(&format!("{h} ink {level:?} {touch:?}"), f.ink, f.fill, 4.5);
                    need(
                        &format!("{h} text {level:?} {touch:?}"),
                        f.text,
                        f.fill,
                        4.5,
                    );
                    // r51:desk — what is cut into the body: the level's words on its well,
                    // the knob's lit value on its plate, the scale's 0 dB mark and its
                    // quieter ticks (2:1, a rhythm the 0 dB mark is read against).
                    let k = f.sunk;
                    let on = format!("{h} {level:?} {touch:?}");
                    need(
                        &format!("level on its well {on}"),
                        k.plate_text,
                        k.plate,
                        4.5,
                    );
                    need(&format!("arc on the plate {on}"), d.arc, k.plate, 3.0);
                    need(
                        &format!("arc auto on the plate {on}"),
                        d.arc_auto,
                        k.plate,
                        3.0,
                    );
                    need(
                        &format!("modulated on the plate {on}"),
                        d.modulated,
                        k.plate,
                        3.0,
                    );
                    need(&format!("0 dB tick {on}"), k.zero, f.fill, 3.0);
                    need(&format!("tick {on}"), k.tick, f.fill, 2.0);
                }
                for pad in [false, true] {
                    for sel in [false, true] {
                        let k = d.key(hue, level, pad, sel);
                        let what = format!("{h} key {level:?} pad {pad} selected {sel}");
                        need(&what, k.ink, k.top, 4.5);
                    }
                }
            }
            need(&format!("{h} clip ink"), x.clip_ink, x.clip_name, 4.5);
            need(&format!("{h} clip note"), x.clip_note, x.clip_body, 3.0);
            need(
                &format!("{h} muted ink"),
                x.clip_muted_ink,
                x.clip_muted_name,
                4.5,
            );
            need(
                &format!("{h} muted note"),
                x.clip_muted_note,
                x.clip_muted_body,
                3.0,
            );
            need(
                &format!("{h} lit step on its beat"),
                d.step_lit,
                x.beat,
                3.0,
            );
            // r51:desk — a lit step in its channel's hue, on its off steps.
            need(
                &format!("{h} own lit step on its beat"),
                x.step_lit,
                x.beat,
                3.0,
            );
            need(
                &format!("{h} own lit step off beat"),
                x.step_lit,
                t.step_odd,
                3.0,
            );
        }
        // r51:desk — a strip without a colour (the master's) and what is cut into it.
        for touch in [Touch::Rest, Touch::Hover, Touch::Selected] {
            let f = d.face(None, TrackColour::Band, touch);
            let k = f.sunk;
            need(
                &format!("plain level {touch:?}"),
                k.plate_text,
                k.plate,
                4.5,
            );
            need(&format!("plain arc {touch:?}"), d.arc, k.plate, 3.0);
            need(&format!("plain 0 dB {touch:?}"), k.zero, f.fill, 3.0);
        }
        // The marks on the families' bodies.
        for hue in [
            t.hue_dynamics,
            t.hue_mod,
            t.hue_tone,
            t.hue_space,
            t.hue_source,
            t.hue_output,
        ] {
            for level in TrackColour::ALL {
                for touch in [Touch::Rest, Touch::Hover, Touch::Selected] {
                    let f = d.face(Some(hue), level, touch).fill;
                    let on = format!("on {hue:?} {level:?} {touch:?}");
                    need(&format!("solo badge {on}"), d.badge_solo, f, 3.0);
                    need(&format!("auto badge {on}"), d.badge_auto, f, 3.0);
                    need(&format!("violet LED {on}"), d.led_modulation, f, 3.0);
                    need(&format!("header meter {on}"), d.meter_header, f, 3.0);
                }
            }
        }
    }
    assert!(
        low.is_empty(),
        "{} too low, the first: {:#?}",
        low.len(),
        &low[..low.len().min(60)]
    );
}

#[test]
fn a_theme_s_desk_is_made_once() {
    let t = preset(LOOKS[0]);
    let a = desk_tokens::of(&t);
    let b = desk_tokens::of(&t);
    assert!(std::rc::Rc::ptr_eq(&a, &b), "kept, not mixed again");
    // Another theme's is its own, and the first is still kept.
    let other = desk_tokens::of(&preset(LOOKS[2]));
    assert_ne!(a.plate, other.plate);
    assert!(std::rc::Rc::ptr_eq(&a, &desk_tokens::of(&t)));
    // A recoloured token is another desk (a user's own theme).
    let mut mine = t;
    mine.strip = Color32::from_rgb(0x30, 0x30, 0x30);
    assert_ne!(desk_tokens::of(&mine).plate, a.plate);
}

#[test]
fn track_colour_is_ten_per_cent_by_default_and_a_band_only_desk_is_plain() {
    assert_eq!(TrackColour::default(), TrackColour::Soft);
    assert_eq!(desk_tokens::track_colour(), TrackColour::Soft);
    let t = preset(LOOKS[0]);
    let d = desk_tokens::of(&t);
    let hue = t.hue_tone;
    let band = d.face(Some(hue), TrackColour::Band, Touch::Rest);
    assert_eq!(band.fill, t.strip, "0 %: the theme's own strip");
    assert_eq!(d.face(None, TrackColour::Strong, Touch::Rest).fill, t.strip);
    let at = |l, x| d.face(Some(hue), l, x).fill;
    assert_eq!(
        at(TrackColour::Soft, Touch::Hover),
        at(TrackColour::Strong, Touch::Rest),
        "the hover is one step up"
    );
    desk_tokens::with_track_colour(TrackColour::Strong, || {
        assert_eq!(desk_tokens::track_colour(), TrackColour::Strong);
    });
    assert_eq!(desk_tokens::track_colour(), TrackColour::Soft);
}
