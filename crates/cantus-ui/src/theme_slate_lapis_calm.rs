//! **Slate Lapis, Calm** and **Slate Lapis, Grey** (round 43, `polish`,
//! `docs/round43/look-plan.md`): Slate Lapis Night in quiet rooms. Three design analyses of
//! Cantus beside FL Studio at the same scale found the same first cause of the gap: the
//! room spent the colour (91 % of a Lapis Night window's pixels saturated, FL's 8.5 %) and
//! its deep tones sank to black (the lanes, wells and meters' ground at L\* 2–7). Track
//! colours, meters and states had nothing calm to stand on.
//!
//! So these rooms are drawn by role, in CIE L\*C\*h, each at one hue:
//!
//! - **Every plane that carries text keeps Lapis Night's luminance** to the 8-bit step (the
//!   panel L\* 15.5, the bars, strips and decks 23.2, the raised sheets 31.3, the inks 55–77),
//!   so every contrast Lapis Night holds — the status hues', the instruments' accents', the
//!   values' — these rooms hold.
//! - **Their colour is cut**: Calm a light lapis (C\* ≤ 14 at 272°: still blue, the owner's
//!   word — "part of its personality"), Grey nearly none (C\* ≤ 6 at 245°, a cool grey, for
//!   those who want FL's calm; the owner asked for it as an option).
//! - **The deep is lifted out of the black**: the shadows, the meters' ground, the window's
//!   ground, the wells and value fields and the lanes at L\* 7.5–13, under the panel still.
//!
//! The lapis on the selection, the gold readouts, the text, the keys, the caps, the meters
//! and the hues are Slate Lapis Night's: the colour is spent on what means something.
//! Slate Lapis Night, the owner's round-40 room, stays as the intense option.

use crate::kit::tokens::Tokens;
use crate::theme::Theme;
use crate::theme_family::palette_of;
use crate::theme_slate_lapis::{slate_lapis_night_tokens, NIGHT_VEIL};
use egui::Color32;

const fn hex(v: u32) -> Color32 {
    Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

const fn alpha(v: u32, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied_const((v >> 16) as u8, (v >> 8) as u8, v as u8, a)
}

/// The most chroma (CIE C\*) a neutral of each room takes.
pub const CALM_CHROMA: f32 = 14.0;
pub const GREY_CHROMA: f32 = 6.0;

/// Slate Lapis, Calm: Slate Lapis Night's tokens with a light lapis room.
pub const fn slate_lapis_calm_tokens() -> Tokens {
    Tokens {
        // The deep: shadows, the meters' ground, the window's ground — dark, never black.
        inner_shadow: hex(0x111722),
        meter_well: hex(0x131924),
        ink: hex(0x151b26),
        device_ground: hex(0x151b26),
        // The wells and value fields.
        well: hex(0x181e29),
        value_pill: hex(0x181e29),
        // The lanes, lifted, and their lines at Lapis Night's luminance.
        row_black: hex(0x161c27),
        row_white: hex(0x16202f),
        grid: hex(0x1d2635),
        grid_strong: hex(0x273141),
        grid_bar: hex(0x3b4555),
        // The panel (browser, inspector).
        panel: hex(0x1e2736),
        panel_light: hex(0x1e2736),
        // The bars, the strips, the decks.
        toolbar: hex(0x2e3847),
        panel_raised: hex(0x2e3847),
        strip: hex(0x2e3847),
        deck: hex(0x2e3847),
        deck_title: hex(0x323c4c),
        menu_band: hex(0x374151),
        lip: hex(0x3d4757),
        // The raised sheets and the chosen strip.
        strip_selected: hex(0x414a5b),
        header_cell: hex(0x414a5b),
        menu: hex(0x414a5b),
        step_odd: hex(0x414a5b),
        step_even: hex(0x4c5566),
        disabled: hex(0x525c6d),
        // The room's inks.
        edge: hex(0x78869d),
        placeholder: hex(0x97a5bf),
        text_dim: hex(0xbbbfc8),
        label: hex(0xbbbfc8),
        // The lane's veil over a clip's body, as Lapis Night lays it.
        track_veil: alpha(0x161c27, NIGHT_VEIL),
        // 40 % toward the lapis from the raised plane, as Lapis Night's hover.
        menu_hover: hex(0x596d99),
        ..slate_lapis_night_tokens()
    }
}

/// Slate Lapis, Grey: Slate Lapis Night's tokens with a cool grey room.
pub const fn slate_lapis_grey_tokens() -> Tokens {
    Tokens {
        inner_shadow: hex(0x151719),
        meter_well: hex(0x17191b),
        ink: hex(0x191b1d),
        device_ground: hex(0x191b1d),
        well: hex(0x1c1e20),
        value_pill: hex(0x1c1e20),
        row_black: hex(0x1a1c1e),
        row_white: hex(0x192125),
        grid: hex(0x1f272b),
        grid_strong: hex(0x2a3236),
        grid_bar: hex(0x3e464b),
        panel: hex(0x20282c),
        panel_light: hex(0x20282c),
        toolbar: hex(0x31383d),
        panel_raised: hex(0x31383d),
        strip: hex(0x31383d),
        deck: hex(0x31383d),
        deck_title: hex(0x353d41),
        menu_band: hex(0x3a4247),
        lip: hex(0x40484d),
        strip_selected: hex(0x434b50),
        header_cell: hex(0x434b50),
        menu: hex(0x434b50),
        step_odd: hex(0x434b50),
        step_even: hex(0x4e565b),
        disabled: hex(0x545c62),
        edge: hex(0x788790),
        placeholder: hex(0x96a7b2),
        text_dim: hex(0xb7c1c7),
        label: hex(0xb7c1c7),
        track_veil: alpha(0x1a1c1e, NIGHT_VEIL),
        menu_hover: hex(0x5b6e92),
        ..slate_lapis_night_tokens()
    }
}

fn theme_of(name: &str, t: Tokens) -> Theme {
    let mut theme =
        Theme::from_palette(name, &palette_of(&t, t.brand, t.brand_bright)).with_kit(&t);
    theme.system = t.system;
    theme
}

/// Slate Lapis, Calm.
pub fn slate_lapis_calm() -> Theme {
    theme_of("Slate Lapis Calm", slate_lapis_calm_tokens())
}

/// Slate Lapis, Grey.
pub fn slate_lapis_grey() -> Theme {
    theme_of("Slate Lapis Grey", slate_lapis_grey_tokens())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::color::{contrast, luminance};
    use crate::kit::tokens::Tok;

    /// CIE L\*a\*b\* of an sRGB colour.
    fn lab(c: Color32) -> (f32, f32, f32) {
        let lin = |v: u8| {
            let v = v as f32 / 255.0;
            if v <= 0.04045 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        let (r, g, b) = (lin(c.r()), lin(c.g()), lin(c.b()));
        let x = (0.4124 * r + 0.3576 * g + 0.1805 * b) / 0.95047;
        let y = 0.2126 * r + 0.7152 * g + 0.0722 * b;
        let z = (0.0193 * r + 0.1192 * g + 0.9505 * b) / 1.08883;
        let f = |t: f32| {
            if t > 0.008856 {
                t.cbrt()
            } else {
                7.787 * t + 16.0 / 116.0
            }
        };
        let (fx, fy, fz) = (f(x), f(y), f(z));
        (116.0 * fy - 16.0, 500.0 * (fx - fy), 200.0 * (fy - fz))
    }

    fn chroma(c: Color32) -> f32 {
        let (_, a, b) = lab(c);
        (a * a + b * b).sqrt()
    }

    /// The planes that carry text, which keep Lapis Night's luminance.
    const TEXT_PLANES: [&str; 18] = [
        "panel",
        "panel_light",
        "toolbar",
        "panel_raised",
        "strip",
        "deck",
        "deck_title",
        "menu_band",
        "lip",
        "strip_selected",
        "header_cell",
        "menu",
        "step_odd",
        "step_even",
        "disabled",
        "grid",
        "grid_strong",
        "grid_bar",
    ];

    /// The deep, lifted out of Lapis Night's black.
    const DEEP: [&str; 8] = [
        "inner_shadow",
        "meter_well",
        "ink",
        "device_ground",
        "well",
        "value_pill",
        "row_black",
        "row_white",
    ];

    fn field(t: &Tokens, name: &str) -> Color32 {
        let tok = Tok::ALL.iter().find(|k| k.field() == name).expect(name);
        t.get(*tok)
    }

    fn rooms() -> [(&'static str, Tokens, f32); 2] {
        [
            ("calm", slate_lapis_calm_tokens(), CALM_CHROMA),
            ("grey", slate_lapis_grey_tokens(), GREY_CHROMA),
        ]
    }

    #[test]
    fn the_quiet_rooms_spend_little_colour() {
        let night = slate_lapis_night_tokens();
        for (room, t, most) in rooms() {
            for name in TEXT_PLANES.iter().chain(DEEP.iter()) {
                let c = chroma(field(&t, name));
                assert!(c <= most + 0.5, "{room}: {name} has C* {c:.1}");
            }
            // Lapis Night's panel holds several times the colour.
            assert!(chroma(night.panel) > 2.0 * most, "{room}");
        }
        // Calm is still blue, Grey nearly grey.
        assert!(chroma(slate_lapis_calm_tokens().toolbar) >= 9.0);
        assert!(chroma(slate_lapis_grey_tokens().toolbar) <= GREY_CHROMA);
    }

    #[test]
    fn every_plane_that_carries_text_keeps_lapis_nights_luminance() {
        let night = slate_lapis_night_tokens();
        for (room, t, _) in rooms() {
            for name in TEXT_PLANES
                .iter()
                .chain(["edge", "placeholder", "text_dim"].iter())
            {
                let (a, b) = (luminance(field(&t, name)), luminance(field(&night, name)));
                assert!(
                    (a - b).abs() <= 0.0035 + 0.02 * b,
                    "{room}: {name} {a:.4} vs {b:.4}"
                );
            }
        }
    }

    #[test]
    fn the_deep_is_lifted_out_of_the_black_and_stays_under_the_panel() {
        let night = slate_lapis_night_tokens();
        for (room, t, _) in rooms() {
            for name in DEEP {
                let (now, was) = (field(&t, name), field(&night, name));
                assert!(lab(now).0 >= 7.0, "{room}: {name} sinks to black");
                assert!(lab(now).0 > lab(was).0 + 2.0, "{room}: {name} not lifted");
                // Under the panel still (the lighter lane, `row_white`, nearest it).
                assert!(
                    contrast(now, t.panel) >= 1.08,
                    "{room}: {name} meets the panel"
                );
            }
            // A well sits under the bar it is cut in: a visible step, no hole.
            let well = contrast(t.well, t.toolbar);
            assert!(
                (1.3..=1.8).contains(&well),
                "{room}: well to bar {well:.2}:1"
            );
            assert_eq!(t.track_veil.a(), NIGHT_VEIL, "{room}");
        }
    }

    #[test]
    fn they_are_lapis_night_but_for_their_rooms() {
        let night = slate_lapis_night_tokens();
        for (room, t, _) in rooms() {
            assert!(
                t.legibility_failures().is_empty(),
                "{room}: {:?}",
                t.legibility_failures()
            );
            assert_eq!(t.brand, night.brand, "{room}");
            assert_eq!(t.selection, night.selection, "{room}");
            assert_eq!(t.readout, night.readout, "{room}");
            assert_eq!(t.text, night.text, "{room}");
            assert_eq!(t.system, night.system, "{room}");
            assert_eq!(t.dark, night.dark, "{room}");
        }
    }
}
