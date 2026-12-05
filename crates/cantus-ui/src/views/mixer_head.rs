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

/// OKLab of an sRGB colour (Björn Ottosson's matrices).
pub(crate) fn oklab(c: Color32) -> [f32; 3] {
    let lin = |v: u8| {
        let v = f32::from(v) / 255.0;
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    let (r, g, b) = (lin(c.r()), lin(c.g()), lin(c.b()));
    let l = 0.412_221_46 * r + 0.536_332_55 * g + 0.051_445_995 * b;
    let m = 0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b;
    let s = 0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b;
    let (l, m, s) = (l.cbrt(), m.cbrt(), s.cbrt());
    [
        0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s,
        1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s,
        0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s,
    ]
}

/// Linear sRGB of an OKLab colour (may fall outside 0…1).
fn linear_of(lab: [f32; 3]) -> [f32; 3] {
    let [ll, a, b] = lab;
    let l = ll + 0.396_337_78 * a + 0.215_803_76 * b;
    let m = ll - 0.105_561_346 * a - 0.063_854_17 * b;
    let s = ll - 0.089_484_18 * a - 1.291_485_5 * b;
    let (l, m, s) = (l * l * l, m * m * m, s * s * s);
    [
        4.076_741_7 * l - 3.307_711_6 * m + 0.230_969_94 * s,
        -1.268_438 * l + 2.609_757_4 * m - 0.341_319_38 * s,
        -0.004_196_086_3 * l - 0.703_418_6 * m + 1.707_614_7 * s,
    ]
}

fn srgb_of(lin: [f32; 3]) -> Color32 {
    let enc = |v: f32| {
        let v = v.clamp(0.0, 1.0);
        let e = if v <= 0.003_130_8 {
            v * 12.92
        } else {
            1.055 * v.powf(1.0 / 2.4) - 0.055
        };
        (e * 255.0).round().clamp(0.0, 255.0) as u8
    };
    Color32::from_rgb(enc(lin[0]), enc(lin[1]), enc(lin[2]))
}

/// OKLCH (lightness, chroma, hue in radians) of an sRGB colour.
pub(crate) fn oklch(c: Color32) -> [f32; 3] {
    let [l, a, b] = oklab(c);
    [l, a.hypot(b), b.atan2(a)]
}

/// The sRGB colour of OKLCH `(l, c, h)`, its chroma taken down until the screen can show
/// it (hue and lightness kept).
pub(crate) fn from_oklch(l: f32, c: f32, h: f32) -> Color32 {
    let (sin, cos) = h.sin_cos();
    let mut c = c.max(0.0);
    for _ in 0..24 {
        let lin = linear_of([l, c * cos, c * sin]);
        if lin.iter().all(|v| (-0.0005..=1.0005).contains(v)) {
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
        StripHead::Equal | StripHead::Band => {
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
