//! r45:roll — a technique's mark (ADR 0170): drawn by hand at any size (ADR 0024), never as
//! text, so it never collides — on a note in the grid and in the technique lane. Each mark is
//! a score's or a tab's sign: a dot for staccato, a wedge, a plus for pizzicato, three slashes
//! for tremolo, an ✕ for a dead note, "P.M."'s bracket, a diamond for a harmonic, an arc for a
//! hammer-on, a slash for a slide, a curved arrow for a bend, a wave for vibrato.

use crate::kit::brush::{Brush, Fill};
use cantus_core::play_profile::{Glyph, Group, TechId};
use egui::{pos2, vec2, Color32, Pos2};

/// The colour a technique's group takes, from the theme (never a literal colour): the stroke
/// in the note's ink, a muting colour in the highlight, the dead note in the danger colour, a
/// harmonic between the highlight and the text.
pub fn ink(id: TechId, note_ink: Color32, t: &crate::kit::Tokens) -> Color32 {
    if id == cantus_core::play_profile::tech::DEAD_NOTE {
        return t.danger;
    }
    match id.group() {
        Group::Colour => t.highlight,
        Group::Harmonic => crate::kit::color::mix(t.highlight, t.text, 0.5),
        Group::Connect | Group::Pitch => crate::kit::color::mix(note_ink, t.text, 0.6),
        _ => note_ink,
    }
}

/// [`ink`], held to 3:1 on the background `bg` (ADR 0024's non-text floor): a technique colour
/// a theme makes too faint there takes the theme's text colour.
pub fn ink_on(id: TechId, note_ink: Color32, t: &crate::kit::Tokens, bg: Color32) -> Color32 {
    let c = ink(id, note_ink, t);
    if crate::kit::color::contrast(c, bg) >= 3.0 {
        c
    } else {
        t.text
    }
}

/// The mark of `g`, centred on `c`, `h` tall, in `ink`.
pub fn mark(b: &mut Brush, c: Pos2, h: f32, g: Glyph, ink: Color32) {
    let w = (h * 0.12).max(b.px());
    let r = h * 0.5;
    match g {
        Glyph::Line => b.segment(c - vec2(r, 0.0), c + vec2(r, 0.0), w, ink, true),
        Glyph::Tie => b.arc(
            c + vec2(0.0, -r * 0.3),
            r,
            0.3,
            std::f32::consts::PI - 0.3,
            w,
            ink,
            true,
        ),
        Glyph::Dot => b.dot(c, r * 0.32, ink),
        Glyph::Wedge => b.polygon(
            &[
                c + vec2(-r * 0.35, -r),
                c + vec2(r * 0.35, -r),
                c + vec2(0.0, r),
            ],
            ink,
        ),
        Glyph::Accent => b.polyline(
            &[
                c + vec2(-r, -r * 0.6),
                c + vec2(r, 0.0),
                c + vec2(-r, r * 0.6),
            ],
            w,
            ink,
        ),
        Glyph::Plus => {
            b.segment(c - vec2(r, 0.0), c + vec2(r, 0.0), w, ink, true);
            b.segment(c - vec2(0.0, r), c + vec2(0.0, r), w, ink, true);
        }
        Glyph::Slashes => {
            for k in [-1.0f32, 0.0, 1.0] {
                let o = vec2(0.0, k * r * 0.55);
                b.segment(
                    c + o + vec2(-r * 0.8, r * 0.25),
                    c + o + vec2(r * 0.8, -r * 0.25),
                    w,
                    ink,
                    true,
                );
            }
        }
        Glyph::Bar => b.rect(
            egui::Rect::from_center_size(c, vec2(r * 1.6, w * 2.0)),
            Fill::Solid(ink),
        ),
        Glyph::Stick => {
            b.segment(
                c + vec2(-r, r * 0.4),
                c + vec2(r, -r * 0.4),
                w * 1.6,
                ink,
                true,
            );
            b.dot(c + vec2(r, -r * 0.4), w * 1.3, ink);
        }
        Glyph::Cross => {
            b.segment(
                c + vec2(-r * 0.7, -r * 0.7),
                c + vec2(r * 0.7, r * 0.7),
                w * 1.3,
                ink,
                true,
            );
            b.segment(
                c + vec2(-r * 0.7, r * 0.7),
                c + vec2(r * 0.7, -r * 0.7),
                w * 1.3,
                ink,
                true,
            );
        }
        Glyph::Ring => b.circle_stroke(c, r * 0.6, w, ink),
        Glyph::Bracket => {
            // P.M.'s bracket: a line with its end dropped.
            b.polyline(
                &[
                    c + vec2(-r, -r * 0.4),
                    c + vec2(r, -r * 0.4),
                    c + vec2(r, r * 0.5),
                ],
                w * 1.2,
                ink,
            );
            b.dot(c + vec2(-r * 0.4, r * 0.3), w * 1.1, ink);
            b.dot(c + vec2(r * 0.15, r * 0.3), w * 1.1, ink);
        }
        Glyph::Bridge | Glyph::Neck => {
            let x = if g == Glyph::Bridge {
                r * 0.5
            } else {
                -r * 0.5
            };
            b.segment(c + vec2(-r, r * 0.6), c + vec2(r, r * 0.6), w, ink, true);
            b.segment(
                c + vec2(x, -r * 0.7),
                c + vec2(x, r * 0.6),
                w * 1.4,
                ink,
                true,
            );
        }
        Glyph::Mute => {
            b.circle_stroke(c, r * 0.6, w, ink);
            b.segment(
                c + vec2(-r * 0.8, 0.0),
                c + vec2(r * 0.8, 0.0),
                w,
                ink,
                true,
            );
        }
        Glyph::Diamond => {
            let pts = [
                c + vec2(0.0, -r),
                c + vec2(r * 0.75, 0.0),
                c + vec2(0.0, r),
                c + vec2(-r * 0.75, 0.0),
                c + vec2(0.0, -r),
            ];
            b.polyline(&pts, w, ink);
        }
        Glyph::ArcUp => b.arc(
            c + vec2(0.0, r * 0.4),
            r,
            std::f32::consts::PI + 0.35,
            2.0 * std::f32::consts::PI - 0.35,
            w,
            ink,
            true,
        ),
        Glyph::ArcDown => b.arc(
            c + vec2(0.0, -r * 0.4),
            r,
            0.35,
            std::f32::consts::PI - 0.35,
            w,
            ink,
            true,
        ),
        Glyph::Slide => b.segment(
            c + vec2(-r, r * 0.6),
            c + vec2(r, -r * 0.6),
            w * 1.2,
            ink,
            true,
        ),
        Glyph::SlideIn => b.segment(
            c + vec2(-r, r * 0.8),
            c + vec2(0.0, 0.0),
            w * 1.2,
            ink,
            true,
        ),
        Glyph::SlideOut => b.segment(c, c + vec2(r, r * 0.8), w * 1.2, ink, true),
        Glyph::Bend | Glyph::Release => {
            let up = g == Glyph::Bend;
            let (y0, y1) = if up { (r, -r * 0.6) } else { (-r * 0.6, r) };
            let pts: Vec<Pos2> = (0..=6)
                .map(|i| {
                    let u = i as f32 / 6.0;
                    pos2(c.x - r * 0.6 + u * r * 1.1, c.y + y0 + (y1 - y0) * (u * u))
                })
                .collect();
            b.polyline(&pts, w, ink);
            let tip = pts[6];
            let back = if up {
                vec2(-r * 0.35, r * 0.3)
            } else {
                vec2(-r * 0.35, -r * 0.3)
            };
            b.polygon(
                &[
                    tip + vec2(r * 0.15, 0.0),
                    tip + back,
                    tip + vec2(-back.x * 0.2, back.y * 1.4),
                ],
                ink,
            );
        }
        Glyph::Wave => {
            // One turn of a sine, sampled at tenths (no transcendental in a painter).
            const WAVE: [f32; 11] = [
                0.0, 0.59, 0.95, 0.95, 0.59, 0.0, -0.59, -0.95, -0.95, -0.59, 0.0,
            ];
            let pts: Vec<Pos2> = WAVE
                .iter()
                .enumerate()
                .map(|(i, y)| pos2(c.x - r + 2.0 * r * i as f32 / 10.0, c.y + r * 0.35 * y))
                .collect();
            b.polyline(&pts, w, ink);
        }
        Glyph::OnString => b.segment(
            c + vec2(-r, r * 0.4),
            c + vec2(r, r * 0.4),
            w * 1.4,
            ink,
            true,
        ),
        Glyph::FromAir => {
            b.segment(c + vec2(-r, r * 0.4), c + vec2(r, r * 0.4), w, ink, true);
            b.segment(c + vec2(-r * 0.4, -r), c + vec2(0.0, r * 0.2), w, ink, true);
        }
        Glyph::Part => b.rrect_stroke(
            egui::Rect::from_center_size(c, vec2(r * 1.6, r * 0.9)),
            r * 0.2,
            w,
            ink,
        ),
        Glyph::Letter => b.rrect(
            egui::Rect::from_center_size(c, vec2(r * 1.2, r * 1.2)),
            r * 0.25,
            Fill::Solid(ink),
        ),
        // r45:roll — marcato's roof.
        Glyph::Marcato => b.polyline(
            &[
                c + vec2(-r * 0.7, r * 0.6),
                c + vec2(0.0, -r * 0.8),
                c + vec2(r * 0.7, r * 0.6),
            ],
            w * 1.3,
            ink,
        ),
        // r47:drummer (ADR 0183) — grace notes as a score writes them.
        Glyph::Grace1 | Glyph::Grace2 | Glyph::Grace3 => {
            crate::views::drum_grid_paint::grace_sign(b, c, h, grace_count(g), ink)
        }
    }
}

/// r47:drummer — how many grace notes a grace glyph writes (0 for every other glyph).
pub fn grace_count(g: Glyph) -> usize {
    match g {
        Glyph::Grace1 => 1,
        Glyph::Grace2 => 2,
        Glyph::Grace3 => 3,
        _ => 0,
    }
}

/// The glyph of a technique (a track's own: a filled box).
pub fn glyph_of(id: TechId) -> Glyph {
    id.def().map_or(Glyph::Letter, |d| d.glyph)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::color::{contrast, mix};

    /// Every technique's mark in the lane stands 3:1 or more on the lane in every theme, for
    /// tracks of any colour.
    #[test]
    fn every_mark_stands_three_to_one_on_the_lane_in_every_theme() {
        let tracks = [
            Color32::from_rgb(200, 120, 40),
            Color32::from_rgb(60, 140, 220),
            Color32::from_rgb(120, 200, 90),
            Color32::from_rgb(230, 230, 230),
            Color32::from_rgb(30, 30, 30),
        ];
        for (name, make) in crate::kit::appearance::PRESETS {
            let t = make().kit_tokens();
            for track in tracks {
                let note_ink = mix(track, t.text, 0.55);
                for d in cantus_core::play_profile::TECHS {
                    let c = ink_on(d.id, note_ink, &t, t.panel);
                    let r = contrast(c, t.panel);
                    assert!(r >= 3.0, "{name}: {} at {r:.2}:1", d.name);
                }
            }
        }
    }
}
