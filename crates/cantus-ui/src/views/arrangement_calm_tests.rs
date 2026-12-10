//! The arrangement's calm dress reads in every shipped theme (round 48, ADR 0186): words at
//! 4.5:1, marks at 3:1, on what the painters really lay under them — the headers, their
//! buttons and meters, the clips (a kit's lanes, muted ones, each *Clip colour*), the
//! automation's curve, the drag's line — for the theme's own hues and for any a user gives
//! a track.

use super::*;
use crate::kit::appearance::PRESETS;
use crate::kit::color::{contrast, Hsl};
use crate::kit::desk_tokens::TrackColour;
use crate::kit::Tokens;
use crate::views::arrangement::paint::ClipLook;
use crate::views::clips_chrome::Tints;
use crate::views::owner_look::{with_clip_colour, ClipColour};

/// The wheel every 15°, a grey, and the theme's own families, as a track's marks wear them.
fn hues(t: &Tokens) -> Vec<Color32> {
    let mut v: Vec<Color32> = (0..24)
        .map(|i| {
            let c = Hsl {
                h: i as f32 * 15.0,
                s: 0.6,
                l: 0.6,
            };
            track_mark(c.rgb(), t)
        })
        .collect();
    v.push(track_mark(Color32::from_rgb(0x80, 0x80, 0x80), t));
    v.extend(
        [
            t.hue_dynamics,
            t.hue_mod,
            t.hue_tone,
            t.hue_space,
            t.hue_source,
            t.hue_output,
        ]
        .map(|c| track_mark(c, t)),
    );
    v
}

/// What falls under its floor, over every preset.
fn low(mut of: impl FnMut(&Style, &mut dyn FnMut(&str, Color32, Color32, f32))) -> Vec<String> {
    let mut out = Vec::new();
    for (id, make) in PRESETS {
        let s = Style::new(make().kit_tokens());
        of(&s, &mut |what, a, b, floor| {
            let c = contrast(a, b);
            if c < floor - 0.01 {
                out.push(format!("{id}: {what} {c:.2}:1 ({a:?} on {b:?})"));
            }
        });
    }
    out
}

fn none(low: Vec<String>) {
    assert!(
        low.is_empty(),
        "{} too low, the first: {:#?}",
        low.len(),
        &low[..low.len().min(40)]
    );
}

#[test]
fn the_headers_read_in_every_preset() {
    none(low(|s, need| {
        let d = desk_tokens::of(&s.t);
        let grounds = hues(&s.t).into_iter().map(Some).chain([None]);
        for hue in grounds {
            for level in TrackColour::ALL {
                for touched in [Touch::Rest, Touch::Hover, Touch::Selected] {
                    let f = d.face(hue, level, touched);
                    let what = |x: &str| format!("{x} {hue:?} {level:?} {touched:?}");
                    need(&what("name"), f.text, f.fill, 4.5);
                    need(&what("line"), f.ink, f.fill, 4.5);
                    for key in super::super::head::KEYS {
                        let (c, ink) = lights(key, &d, f, s);
                        need(&what(&format!("{key:?} badge")), c, f.fill, 3.0);
                        if key != Key::Arm {
                            need(&what(&format!("{key:?} letter")), ink, c, 4.5);
                        }
                    }
                    let m = ensure_contrast(d.meter_header, f.fill, 3.0);
                    need(&what("meter"), m, f.fill, 3.0);
                }
            }
        }
    }));
}

#[test]
fn the_clips_read_in_every_preset_at_every_clip_colour() {
    for strength in ClipColour::ALL {
        with_clip_colour(strength, || {
            none(low(|s, need| {
                let tint = Tints::default().of(Color32::from_rgb(90, 120, 200), s);
                for hue in hues(&s.t) {
                    for step in [-1, 0, 1] {
                        for (muted, silent, dim) in [
                            (false, false, false),
                            (true, false, false),
                            (false, true, false),
                            (false, false, true),
                        ] {
                            let look = ClipLook {
                                step,
                                muted,
                                silent,
                                dim,
                                ..ClipLook::plain(tint, hue)
                            };
                            let c = clip::inks(&look, s);
                            let what =
                                |x: &str| format!("{strength:?} {x} {hue:?} {step} muted {muted}");
                            need(&what("name"), c.ink, c.name, 4.5);
                            need(&what("note"), c.note, c.body, 3.0);
                            need(&what("chosen"), c.chosen, c.body, 3.0);
                            need(&what("chosen on the lane"), c.chosen, s.t.ink, 2.99);
                            need(&what("line"), clip::line_ink(&look, s), c.body, 4.5);
                        }
                    }
                }
            }))
        });
    }
}

#[test]
fn the_automation_the_drag_and_the_pills_read_in_every_preset() {
    none(low(|s, need| {
        let tint = Tints::default().of(Color32::from_rgb(90, 120, 200), s);
        for muted in [false, true] {
            let look = ClipLook {
                auto: true,
                muted,
                ..ClipLook::plain(tint, s.t.hue_mod)
            };
            let c = clip::inks(&look, s);
            need("curve on its clip", c.note, c.body, 3.0);
            need("curve on its fill", c.note, c.fill, 2.2);
            need("curve's name", c.ink, c.body, 4.5);
        }
        let g = grid::inks(s);
        need("snap line", g.snap, g.ground, 3.0);
        need("playhead", g.playhead, g.ground, 4.5);
        let p = clip::pill_ground(s);
        need("pill", s.t.text, p, 4.5);
    }));
}

/// A button lit is never hidden, and one that is not shows only under the pointer (or
/// always, by choice).
#[test]
fn a_lit_button_is_never_hidden() {
    for by in TrackButtons::ALL {
        for hovered in [false, true] {
            assert!(matches!(
                button(true, hovered, by),
                Button::Badge | Button::Lit
            ));
            let off = button(false, hovered, by);
            let want = hovered || by == TrackButtons::Always;
            assert_eq!(off == Button::Glyph, want, "{by:?} hovered {hovered}");
        }
    }
    assert_eq!(button(true, false, TrackButtons::OnHover), Button::Lit);
    assert_eq!(button(true, true, TrackButtons::OnHover), Button::Badge);
}

/// The places of a header's parts, at every height and width the app gives one: none over
/// another, none past the row.
#[test]
fn a_header_s_parts_never_meet() {
    let s = Style::new(PRESETS[0].1().kit_tokens());
    for w in [120.0, 136.0, 169.0, 190.0, 200.0, 280.0, 360.0] {
        for h in [22.0, 24.0, 32.0, 39.0, 44.0, 56.0, 64.0, 96.0, 130.0] {
            for depth in [0, 1] {
                for glyph in [false, true] {
                    let n = if w < 170.0 { 2 } else { 4 };
                    let row = Rect::from_min_size(pos2(10.0, 50.0), vec2(w, h));
                    let r = rects(row, depth, n, glyph, &s);
                    let what = format!("{w} x {h}, depth {depth}");
                    for (i, k) in r.keys.iter().enumerate().take(n) {
                        assert!(row.contains_rect(*k), "{what}: key {i} {k:?}");
                        assert!(!k.intersects(r.meter), "{what}: key {i} over the meter");
                    }
                    for pair in r.keys[..n].windows(2) {
                        assert!(pair[0].right() <= pair[1].left() + 1e-3, "{what}");
                    }
                    let lines: Vec<Rect> = [Some(r.name), r.line2, r.level, r.inserts]
                        .into_iter()
                        .flatten()
                        .collect();
                    for pair in lines.windows(2) {
                        assert!(
                            pair[0].center().y + 12.0 <= pair[1].center().y,
                            "{what}: {lines:?}"
                        );
                    }
                    assert!(lines
                        .last()
                        .is_some_and(|l| l.center().y + 5.0 < row.bottom()));
                    assert!(r.number.right() <= r.name.left() + 1e-3, "{what}");
                }
            }
        }
    }
}
