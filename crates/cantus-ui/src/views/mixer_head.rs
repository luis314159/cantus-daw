//! The strip head's colour under the user's choice (round 45, `looks`, ADR 0177 §2; the
//! owner's answer to the FL study, item 3: *A by default, B as a setting, today's kept*).
//!
//! FL's number bands share one saturation and one value across every hue (S 0.33–0.35,
//! V 0.69–0.77 measured, `docs/round45/fl-study.md` FL-5); Cantus's heads ranged OKLCH
//! L 0.367–0.471 and C 0.035–0.088 — a red weighed 2.5 times an ochre. *Equal weight*
//! takes each colour to one OKLCH lightness and chroma, its hue kept: L 0.40 and C 0.07 on
//! a dark theme (the owner's mock-up), and on a light one the lightness a mid grey's head
//! has there today, at C 0.06. A colour with almost no chroma stays grey. A chroma the
//! screen cannot show at that lightness is taken down until it can.
//!
//! The selected strip's head stays as it is today (its colour at 78 %); a muted strip's
//! veils the equal colour as today's veils its own.

use super::look::Pal;
use egui::Color32;

pub(crate) use crate::kit::oklab::oklch; // r48:desk — the kit's, with the desk's tokens
use crate::kit::oklab::{linear_of, shows, srgb_of};

/// The sRGB colour of OKLCH `(l, c, h)`, its chroma taken down until the screen can show
/// it (hue and lightness kept).
pub(crate) fn from_oklch(l: f32, c: f32, h: f32) -> Color32 {
    let (sin, cos) = h.sin_cos();
    let mut c = c.max(0.0);
    for _ in 0..24 {
        let lin = linear_of([l, c * cos, c * sin]);
        if shows(lin) {
            return srgb_of(lin);
        }
        c *= 0.88;
    }
    srgb_of(linear_of([l, 0.0, 0.0]))
}

/// The one lightness and chroma every head wears on this theme under *Equal weight*.
pub(crate) fn equal_target(p: &Pal) -> (f32, f32) {
    if p.dark {
        (0.40, 0.07)
    } else {
        // A mid grey's head as round 43 paints it on this theme: its lightness.
        let grey = p.hue(Color32::from_gray(128), 0.55);
        (oklch(grey)[0], 0.06)
    }
}

/// The colour `c` at the theme's one lightness and chroma, its hue kept; a colour with
/// almost no chroma keeps its own (a grey stays grey).
pub(crate) fn equal(p: &Pal, c: Color32) -> Color32 {
    let (lt, ct) = equal_target(p);
    let [_, cc, h] = oklch(c);
    from_oklch(lt, if cc < 0.02 { cc } else { ct }, h)
}

/// A head's colour under the user's choice: `k` is round 43's strength (0.78 selected, 0.30
/// muted, 0.55 at rest).
pub(crate) fn tile_colour(p: &Pal, hue: Color32, selected: bool, dim: bool) -> Color32 {
    use super::super::owner_look_more::{strip_head, StripHead};
    let classic = |k: f32| p.hue(hue, k);
    match strip_head() {
        StripHead::Classic => classic(if selected {
            0.78
        } else if dim {
            0.30
        } else {
            0.55
        }),
        // (A bright head's band is `bright_band`'s.)
        StripHead::Bright | StripHead::Equal | StripHead::Band => {
            if selected {
                classic(0.78)
            } else if dim {
                // Veiled as round 43 veils it: 0.30 of 0.55 of the way from the base.
                crate::kit::color::mix(p.base, equal(p, hue), 0.30 / 0.55)
            } else {
                equal(p, hue)
            }
        }
    }
}

/// r48:desk — whether the heads are bright bands (the default, ADR 0184).
pub(crate) fn bright() -> bool {
    super::super::owner_look_more::strip_head() == super::super::owner_look_more::StripHead::Bright
}

/// r48:desk — a bright head's band in a strip's colour as its project keeps it, and the ink
/// of the words on it (4.5:1).
pub(crate) fn bright_band(s: &crate::kit::Style, hue: Color32) -> (Color32, Color32) {
    crate::kit::desk_tokens::of(&s.t).band(crate::kit::color::track_mark(hue, &s.t))
}

/// How far down a Wide or Large head the colour reaches under *Number band*: the band
/// behind the number (FL's 20 px), the name below it on the strip's ground.
pub(crate) const BAND: f32 = 20.0;

/// Whether the name sits on the strip's ground rather than on the colour.
pub(crate) fn name_off_tile() -> bool {
    super::super::owner_look_more::strip_head() == super::super::owner_look_more::StripHead::Band
}

/// The id a type icon is recorded under among the heads' icons (`MixerView::head_icon`).
pub(crate) fn kind_id(k: cantus_core::TrackIcon) -> &'static str {
    use cantus_core::TrackIcon as I;
    match k {
        I::Drums => "kind:drums",
        I::Keys => "kind:keys",
        I::Strings => "kind:strings",
        I::Vocal => "kind:vocal",
        I::Synth => "kind:synth",
        I::Fx => "kind:fx",
        I::Dance => "kind:dance",
    }
}

/// Paint the type icons the heads queued, over the region just flushed (`painter` is that
/// region's, clipped): as the arrangement's headers draw them, at the heads' places.
pub(crate) fn paint_kinds(
    queue: &mut Vec<(egui::Rect, cantus_core::TrackIcon, Color32)>,
    painter: &egui::Painter,
) {
    for (r, k, c) in queue.drain(..) {
        crate::icons::paint_track_icon(painter, r, k, c);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::Style;

    #[test]
    fn oklch_round_trips_an_srgb_colour() {
        for c in [
            Color32::from_rgb(200, 60, 50),
            Color32::from_rgb(40, 120, 200),
            Color32::from_rgb(210, 180, 60),
            Color32::from_gray(90),
        ] {
            let [l, ch, h] = oklch(c);
            let back = from_oklch(l, ch, h);
            for (a, b) in [(c.r(), back.r()), (c.g(), back.g()), (c.b(), back.b())] {
                assert!(a.abs_diff(b) <= 1, "{c:?} → {back:?}");
            }
        }
        // White is L 1, black L 0 (the published constants).
        assert!((oklch(Color32::WHITE)[0] - 1.0).abs() < 1e-3);
        assert!(oklch(Color32::BLACK)[0].abs() < 1e-3);
    }

    #[test]
    fn equal_weight_gives_every_hue_one_lightness_and_chroma_in_every_theme() {
        // The demo's colours (Percussion's red, Hats' ochre, Chords' blue, Pluck's green,
        // Bass's violet) and a grey.
        let hues = [
            Color32::from_rgb(196, 64, 72),
            Color32::from_rgb(176, 150, 70),
            Color32::from_rgb(60, 140, 190),
            Color32::from_rgb(70, 160, 110),
            Color32::from_rgb(120, 96, 200),
        ];
        for (id, make) in crate::kit::appearance::PRESETS {
            let s = Style::new(make().kit_tokens());
            let p = Pal::of(&s);
            let (lt, ct) = equal_target(&p);
            for h in hues {
                let [l, c, hh] = oklch(equal(&p, h));
                assert!((l - lt).abs() < 0.01, "{id}: {h:?} at L {l}, wanted {lt}");
                assert!(c <= ct + 0.01, "{id}: chroma {c}");
                // Its hue kept (where the screen kept its chroma).
                let d = (hh - oklch(h)[2]).abs();
                let d = d.min(std::f32::consts::TAU - d);
                assert!(d < 0.12, "{id}: {h:?} hue moved {d}");
            }
            // A grey stays a grey.
            assert!(oklch(equal(&p, Color32::from_gray(128)))[1] < 0.02, "{id}");
        }
    }

    #[test]
    fn the_spread_round_43_had_is_gone() {
        // FL-5: Percussion's red weighed 2.5 times Hats' ochre on Night.
        let s = Style::new(crate::kit::appearance::PRESETS[0].1().kit_tokens());
        let p = Pal::of(&s);
        let red = oklch(equal(&p, Color32::from_rgb(196, 64, 72)))[1];
        let ochre = oklch(equal(&p, Color32::from_rgb(176, 150, 70)))[1];
        assert!(red / ochre < 1.15, "red {red} ochre {ochre}");
    }
}
