//! **Slate Lapis** (round 39, an optional theme of the Slate family, ADR 0111 §2) — made
//! to go with the app's logo #03, *the metal* (a lapis-blue tile with a gold C). It is
//! Slate's system — the same structure ([`System::SLATE`]), text, faces, keys, meters,
//! hues and corners, Night and Paper — with three things of its own, so it is told from
//! Slate at a glance (round 39, `lapis2`, approved by the owner):
//!
//! - **Lapis on the selection.** The accent is lapis — `#7ea2f6` at night, `#2443a8` on
//!   paper (Slate's azure is `#5cafe9` / `#1f6ec2`), its tones derived as Slate derives
//!   its own (the bright tone and lit step 70 % white→accent at night, the band 58.7 %,
//!   the ink on it the accent at 14.3 % of black, the menu's hover 30 % toward it, the
//!   text selection the accent at 35 % of black; on paper the selection and band half
//!   way, the bright tone 84 %, the lit step 78 %, white on it). And the
//!   **selection tint** (`accent.selection_tint`) lays the lapis over every selected
//!   fill — a clip's body, a note, a mixer strip, the selected track's header and lane,
//!   a list's row — and marks the active tab, where Slate keeps its neutral and
//!   track-coloured selections.
//! - **Gold on the readouts and marks**, from the logo's metal: the top bar's position,
//!   time and tempo and the rulers' bar numbers (`text.readout`, `#e2b85a` at night,
//!   `#6e5008` on paper — 4.5:1 and more on the bar, its wells and the panel), the
//!   playhead (`#e2b85a` / `#9a6e1c`), the loop region's ends and its edges along its
//!   whole length (`editor.loop_edge`). No body text, label or button is gold.
//! - **A night-blue room.** Every surface, well and line of Slate's ladder is turned to the
//!   lapis's hue (222° at night, 226° on paper) with its saturation × 4.2 (night) / × 5.5
//!   (paper): a deep lapis blue in Night, a clear blue paper in Paper. (Round 39 shipped
//!   × 1.7 / × 1.8; the owner found it too close to Slate and chose the bluest of three
//!   stronger rooms, round 40 — `docs/round40/look/lapis/`.) **Paper** keeps Slate's own
//!   luminance on every one of them, so every contrast Slate holds, it holds. **Night has
//!   planes of its own since round 43** (`polish`, ADR 0111 §13; the audit measured nine
//!   surfaces of the window inside 1.13:1): the lanes and wells sunken, the panel, the bars
//!   and strips, the raised sheets — each 1.2:1 or more from the next, the lanes 2:1 under
//!   the raised sheets, the upper planes a little less saturated as a lit surface is. Its
//!   labels' ink (`text.placeholder`, the views' ink 3) reads at 4.5:1 on the panel and on
//!   the bars. The text, the keys, the knob and fader caps (the metal), the meters, the
//!   cables' and the status colours are Slate's in both lights.
//!
//! Slate Lapis has been the default since 2026-11-18 (ADR 0111, amended;
//! [`crate::theme::default_theme`]); Slate, round 39's default, does not change.

use crate::kit::system::System;
use crate::kit::tokens::Tokens;
use crate::theme::Theme;
use crate::theme_family::palette_of;
use crate::theme_slate::{slate_night_tokens, slate_paper_tokens};
use egui::Color32;

const fn hex(v: u32) -> Color32 {
    Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

const fn alpha(v: u32, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied_const((v >> 16) as u8, (v >> 8) as u8, v as u8, a)
}

/// The lapis accent at night, and its bright tone.
const NIGHT_LAPIS: Color32 = hex(0x7ea2f6);
const NIGHT_LAPIS_BRIGHT: Color32 = hex(0xa5bef9);
/// The logo's metal at night: the playhead, the loop's edges and the readouts.
const NIGHT_GOLD: Color32 = hex(0xe2b85a);
/// The readouts' second gold at night (6:1 on the bar).
const NIGHT_GOLD_SOFT: Color32 = hex(0xc9a55a);
/// The lapis accent on paper, and its bright tone.
const PAPER_LAPIS: Color32 = hex(0x2443a8);
const PAPER_LAPIS_BRIGHT: Color32 = hex(0x4761b6);
/// The logo's metal on paper: the playhead and the loop's edges.
const PAPER_GOLD: Color32 = hex(0x9a6e1c);
/// The metal as text on paper, deepened to read on the bar and its wells: the readouts.
const PAPER_GOLD_INK: Color32 = hex(0x6e5008);
/// The second readout gold on paper, a step deeper since round 43 (`#7a5a04` read at 4.2:1
/// in the darker wells of the planes).
const PAPER_GOLD_INK_SOFT: Color32 = hex(0x725304);
/// The hue the room turns to (the lapis's own), and how much more colour it takes (the
/// owner's choice, round 40: "C", the bluest).
pub const NIGHT_HUE: f32 = 222.0;
pub const PAPER_HUE: f32 = 226.0;
pub const NIGHT_GAIN: f32 = 4.2;
pub const PAPER_GAIN: f32 = 5.5;

/// A theme of the family: its tokens (and so its system), the palette taken from them.
fn family(name: &str, t: Tokens, accent: Color32, accent_bright: Color32) -> Theme {
    let mut theme = Theme::from_palette(name, &palette_of(&t, accent, accent_bright)).with_kit(&t);
    theme.system = t.system;
    theme
}

/// How far apart two neighbouring planes of the night room are at least (WCAG contrast):
/// lanes → panel → bars and strips → raised sheets (round 43, `polish`).
pub const NIGHT_PLANE_STEP: f32 = 1.2;

/// The same for Paper, whose white leaves less room: the lanes, the panel, the bars
/// and the wells each this far from the next (round 43, `polish`).
pub const PAPER_PLANE_STEP: f32 = 1.07;

/// How much of the lane's veil night lays over a track's large fills (its alpha): round 39
/// laid 150, and every clip was the same grey-navy. The theme asks for its clips
/// in colour (`System::SLATE_COLOURED`, `views::clips_chrome`): the less veil, the less lane the painter
/// mixes into a body — 17.5 % at 32 — and a selected clip's outline is the text's colour,
/// which reads on a body that kept its hue (round 43, `polish`, the audit's finding 2).
pub const NIGHT_VEIL: u8 = 32;

/// The selection tint's strength on a large fill (its alpha), by light.
const NIGHT_TINT: u8 = 46;
const PAPER_TINT: u8 = 26;

/// Slate Lapis, Night: Slate Night in a night-blue room, lapis on the selection, gold on the readouts.
pub const fn slate_lapis_night_tokens() -> Tokens {
    Tokens {
        // The room (round 43, `polish`): five planes of the lapis's hue, each a step a
        // glance tells from the next — see [`NIGHT_PLANES`] and the module's words.
        ink: hex(0x030d25),
        well: hex(0x061332),
        panel: hex(0x112452),
        toolbar: hex(0x1e356a),
        panel_raised: hex(0x1e356a),
        panel_light: hex(0x112452),
        grid: hex(0x0f2352),
        grid_strong: hex(0x172e62),
        grid_bar: hex(0x28427e),
        edge: hex(0x6984c1),
        placeholder: hex(0x8ca4de),
        meter_well: hex(0x01091c),
        strip: hex(0x1e356a),
        strip_selected: hex(0x2d4786),
        header_cell: hex(0x2d4786),
        device_ground: hex(0x030d25),
        deck: hex(0x1e356a),
        deck_title: hex(0x213971),
        value_pill: hex(0x061332),
        step_odd: hex(0x2d4786),
        step_even: hex(0x355296),
        row_white: hex(0x0a183b),
        row_black: hex(0x071331),
        menu: hex(0x2d4786),
        menu_band: hex(0x253e78),
        disabled: hex(0x3758a5),
        inner_shadow: hex(0x010818),
        lip: hex(0x2b4480),
        // The lane veil, nearly lifted (round 43, `polish`, the audit's finding 2): a clip's
        // body wears its track's colour — deep and calm, the lane's dark still mixed into
        // it — where round 39's veil left every track's clips the same grey-navy.
        track_veil: alpha(0x0c204c, NIGHT_VEIL),
        // On the lighter planes the secondary ink, the caps' metal and the knob's rim each
        // rise a step, so they read on the bars and strips as Slate's read on Slate's.
        text_dim: hex(0xb6c0cf),
        label: hex(0xb6c0cf),
        fcap_hi: hex(0x9ca7b3),
        fcap_mid: hex(0x7a8490),
        fcap_lo: hex(0x636d78),
        knob_rim: hex(0x7c8793),
        knob_track: hex(0x7a8591),
        // The accent, lapis, and its tones as Slate derives its own.
        text_select: hex(0x2c3956),
        brand: NIGHT_LAPIS,
        brand_bright: NIGHT_LAPIS_BRIGHT,
        highlight: NIGHT_LAPIS,
        highlight_band: hex(0xb3c8fa),
        highlight_glyph: hex(0x121723),
        selection: NIGHT_LAPIS,
        focus: NIGHT_LAPIS,
        step_odd_lit: NIGHT_LAPIS,
        step_even_lit: NIGHT_LAPIS_BRIGHT,
        // 40 % toward the accent from the raised plane (round 43: the menu's sheet rose).
        menu_hover: hex(0x4d6bb3),
        primary_ink: hex(0x121723),
        // The lapis over every selected fill.
        selection_tint: alpha(0x7ea2f6, NIGHT_TINT),
        // The metal: the readouts, the playhead, the loop's edges.
        readout: NIGHT_GOLD,
        readout_soft: NIGHT_GOLD_SOFT,
        playhead: NIGHT_GOLD,
        loop_edge: NIGHT_GOLD,
        system: System::SLATE_COLOURED,
        ..slate_night_tokens()
    }
}

/// Slate Lapis, Night.
pub fn slate_lapis_night() -> Theme {
    family(
        "Slate Lapis Night",
        slate_lapis_night_tokens(),
        NIGHT_LAPIS,
        NIGHT_LAPIS_BRIGHT,
    )
}

/// Slate Lapis, Paper: Slate Paper on a cool blue-grey paper, lapis on the selection, gold on the readouts.
pub const fn slate_lapis_paper_tokens() -> Tokens {
    Tokens {
        // The room (round 43, `polish`, ADR 0111 §14): planes of the lapis's hue as
        // Night's are, near-white lanes and sheets, a panel, the bars a step under it,
        // the wells a step under the bars — see [`PAPER_PLANE_STEP`].
        ink: hex(0xfbfcff),
        well: hex(0xc8d1ef),
        panel: hex(0xedf1fc),
        toolbar: hex(0xdbe2f7),
        panel_raised: hex(0xdbe2f7),
        panel_light: hex(0xedf1fc),
        grid: hex(0xeff2fd),
        grid_strong: hex(0xe1e7f9),
        grid_bar: hex(0xcbd4f0),
        edge: hex(0x506fd3),
        placeholder: hex(0x2a48a9),
        meter_well: hex(0xfbfcff),
        strip: hex(0xdbe2f7),
        strip_selected: hex(0xced7f3),
        header_cell: hex(0xfbfcff),
        device_ground: hex(0xbccbfb),
        deck: hex(0xdbe2f7),
        deck_title: hex(0xd5dcf4),
        value_pill: hex(0xfbfcff),
        step_odd: hex(0xc8d1ef),
        step_even: hex(0xbbc6eb),
        row_white: hex(0xf5f7fe),
        row_black: hex(0xf8faff),
        menu: hex(0xfbfcff),
        menu_band: hex(0xf0f3fd),
        disabled: hex(0x97a8e1),
        inner_shadow: hex(0xa9b7e6),
        lip: hex(0xf6f8fe),
        // r40:look — the veil stays round 39's paper (`#f4f6fa`), not the bluer room's: a
        // veil as blue as the room laid the blue tracks' bodies at chroma 20.4, past the
        // calm of 20 (`arrangement_legibility`).
        track_veil: alpha(0xf4f6fa, 150),
        // The inks a step darker, to read on the darker bars and wells as Slate Paper's
        // read on its own (the labels' ink measured 2.8-3.3:1 there).
        text_dim: hex(0x36424f),
        label: hex(0x36424f),
        // Automation's violet, modulation's rose and the source hue a step deeper, to read
        // at 4.5:1 on the darker bars and cards (Slate Paper's were moved the least to 4.5:1
        // on its own lighter bar).
        auto: hex(0x6c3dce),
        modulated: hex(0x9f3277),
        hue_source: hex(0x275bac),
        // The accent, lapis, and its tones as Slate derives its own.
        text_select: hex(0x90a0d3),
        brand: PAPER_LAPIS,
        brand_bright: PAPER_LAPIS_BRIGHT,
        highlight: PAPER_LAPIS,
        highlight_band: hex(0x92a1d4),
        highlight_glyph: hex(0xffffff),
        selection: PAPER_LAPIS,
        focus: PAPER_LAPIS,
        step_odd_lit: PAPER_LAPIS,
        step_even_lit: hex(0x546cbb),
        menu_hover: PAPER_LAPIS,
        primary_ink: hex(0xffffff),
        // The lapis over every selected fill.
        selection_tint: alpha(0x2443a8, PAPER_TINT),
        // The metal: the readouts, the playhead, the loop's edges.
        readout: PAPER_GOLD_INK,
        readout_soft: PAPER_GOLD_INK_SOFT,
        playhead: PAPER_GOLD,
        loop_edge: PAPER_GOLD,
        system: System::SLATE,
        ..slate_paper_tokens()
    }
}

/// Slate Lapis, Paper.
pub fn slate_lapis_paper() -> Theme {
    family(
        "Slate Lapis Paper",
        slate_lapis_paper_tokens(),
        PAPER_LAPIS,
        PAPER_LAPIS_BRIGHT,
    )
}

/// The gold of the playhead and the loop's edges in a Slate Lapis theme, by its light.
pub const fn gold(dark: bool) -> Color32 {
    if dark {
        NIGHT_GOLD
    } else {
        PAPER_GOLD
    }
}

/// The room's rule for one colour: Slate's `c` at **its own WCAG luminance**, its hue
/// turned to `hue` and its HSL saturation × `gain` (at most full). The lightness that
/// keeps the luminance is found by bisection, and of the 8-bit colours around it the one
/// whose luminance is nearest wins — so every contrast Slate holds on that surface, the
/// room holds (round 39 `lapis2`; round 40 `look`, the owner's stronger room).
pub fn turned(c: Color32, hue: f32, gain: f32) -> Color32 {
    use crate::kit::color::{luminance, opaque, Hsl};
    let a = c.a();
    let base = opaque(c);
    let target = luminance(base);
    let s = (Hsl::of(base).s * gain).min(1.0);
    let at = |l: f32| Hsl { h: hue, s, l }.rgb();
    let (mut lo, mut hi) = (0.0f32, 1.0f32);
    for _ in 0..32 {
        let mid = 0.5 * (lo + hi);
        if luminance(at(mid)) < target {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let near = [at(lo), at(hi), at(lo - 0.002), at(hi + 0.002)];
    let best = near
        .into_iter()
        .min_by(|x, y| {
            let dx = (luminance(*x) - target).abs();
            let dy = (luminance(*y) - target).abs();
            dx.total_cmp(&dy)
        })
        .unwrap_or(base);
    if a == 255 {
        best
    } else {
        let [r, g, b, _] = best.to_srgba_unmultiplied();
        Color32::from_rgba_unmultiplied(r, g, b, a)
    }
}

/// The room's tokens by field: the surfaces, wells and lines of Slate's ladder that turn
/// to the lapis (the track veil follows the panel).
pub const ROOM_FIELDS: [&str; 28] = [
    "ink",
    "well",
    "panel",
    "toolbar",
    "panel_raised",
    "panel_light",
    "grid",
    "grid_strong",
    "grid_bar",
    "edge",
    "placeholder",
    "meter_well",
    "strip",
    "strip_selected",
    "header_cell",
    "device_ground",
    "deck",
    "deck_title",
    "value_pill",
    "step_odd",
    "step_even",
    "row_white",
    "row_black",
    "menu",
    "menu_band",
    "disabled",
    "inner_shadow",
    "lip",
];

/// `lapis` with its room re-derived from `slate` at `hue` × `gain` — the written tokens'
/// rule, for checking them and for shooting other strengths.
pub fn with_room(lapis: Tokens, slate: &Tokens, hue: f32, gain: f32) -> Tokens {
    use crate::kit::tokens::Tok;
    let mut t = lapis;
    for tok in Tok::ALL {
        if ROOM_FIELDS.contains(&tok.field()) {
            t.set(*tok, turned(slate.get(*tok), hue, gain));
        }
    }
    let [r, g, b, _] = t.panel.to_srgba_unmultiplied();
    t.track_veil = Color32::from_rgba_unmultiplied(r, g, b, slate.track_veil.a());
    t
}

/// Slate Lapis with its room at `gain` instead of the written one, as a theme named
/// `name` — for the shots the owner chooses a strength from (round 40, `look`).
pub fn at_gain(dark: bool, gain: f32, name: &str) -> Theme {
    if dark {
        let t = with_room(
            slate_lapis_night_tokens(),
            &slate_night_tokens(),
            NIGHT_HUE,
            gain,
        );
        family(name, t, NIGHT_LAPIS, NIGHT_LAPIS_BRIGHT)
    } else {
        let t = with_room(
            slate_lapis_paper_tokens(),
            &slate_paper_tokens(),
            PAPER_HUE,
            gain,
        );
        family(name, t, PAPER_LAPIS, PAPER_LAPIS_BRIGHT)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::color::{contrast, luminance, Hsl};
    use crate::kit::tokens::Tok;

    /// The room: the ladder's surfaces, wells and lines that turn to the lapis.
    const ROOM: [&str; 28] = [
        "ink",
        "well",
        "panel",
        "toolbar",
        "panel_raised",
        "panel_light",
        "grid",
        "grid_strong",
        "grid_bar",
        "edge",
        "placeholder",
        "meter_well",
        "strip",
        "strip_selected",
        "header_cell",
        "device_ground",
        "deck",
        "deck_title",
        "value_pill",
        "step_odd",
        "step_even",
        "row_white",
        "row_black",
        "menu",
        "menu_band",
        "disabled",
        "inner_shadow",
        "lip",
    ];

    /// The accent's tones, the selection tint, and the metal.
    const OWN: [&str; 18] = [
        "text_select",
        "brand",
        "brand_bright",
        "highlight",
        "highlight_band",
        "highlight_glyph",
        "selection",
        "focus",
        "step_odd_lit",
        "step_even_lit",
        "menu_hover",
        "primary_ink",
        "selection_tint",
        "readout",
        "readout_soft",
        "playhead",
        "loop_edge",
        "track_veil",
    ];

    /// What Night alone moves from Slate's since round 43: on its lighter planes the
    /// secondary ink, the fader caps' metal and the knob's rim each rise a step.
    const NIGHT_OWN: [&str; 7] = [
        "text_dim",
        "label",
        "fcap_hi",
        "fcap_mid",
        "fcap_lo",
        "knob_rim",
        "knob_track",
    ];

    /// What Paper alone moves from Slate's since round 43: its secondary ink, automation's
    /// and modulation's inks and the source hue, a step darker on its darker bars.
    const PAPER_OWN: [&str; 5] = ["text_dim", "label", "auto", "modulated", "hue_source"];

    /// Which tokens differ between two sets, by their field.
    fn differ(a: &Tokens, b: &Tokens) -> Vec<&'static str> {
        Tok::ALL
            .iter()
            .filter(|tok| a.get(**tok) != b.get(**tok))
            .map(|tok| tok.field())
            .collect()
    }

    fn field(t: &Tokens, name: &str) -> Color32 {
        let tok = Tok::ALL.iter().find(|k| k.field() == name).expect(name);
        t.get(*tok)
    }

    fn pairs() -> [(Tokens, Tokens); 2] {
        [
            (slate_lapis_night_tokens(), slate_night_tokens()),
            (slate_lapis_paper_tokens(), slate_paper_tokens()),
        ]
    }

    #[test]
    fn lapis_is_slate_but_for_its_room_its_selection_and_its_metal() {
        // Slate's text, keys, caps, meters, hues, status colours, corners and face.
        for (lapis, slate) in pairs() {
            for key in differ(&lapis, &slate) {
                assert!(
                    ROOM.contains(&key)
                        || OWN.contains(&key)
                        || (lapis.dark && NIGHT_OWN.contains(&key))
                        || (!lapis.dark && PAPER_OWN.contains(&key)),
                    "{key} differs from Slate"
                );
            }
            let always = [
                "brand",
                "highlight",
                "selection",
                "selection_tint",
                "readout",
                "readout_soft",
                "playhead",
                "loop_edge",
            ];
            for key in ROOM.iter().chain(always.iter()) {
                assert_ne!(field(&lapis, key), field(&slate, key), "{key} is Slate's");
            }
            // Slate's system — and at night, since round 43, its clips in colour.
            let system = if lapis.dark {
                System::SLATE_COLOURED
            } else {
                System::SLATE
            };
            assert_eq!(lapis.system, system);
            assert_eq!(
                (lapis.system.face, lapis.system.keys, lapis.system.cables),
                (System::SLATE.face, System::SLATE.keys, System::SLATE.cables)
            );
            assert_eq!(lapis.dark, slate.dark);
            assert_eq!(
                (lapis.radius, lapis.depth, lapis.density),
                (slate.radius, slate.depth, slate.density)
            );
            assert_eq!(lapis.primary_ink, lapis.highlight_glyph);
            assert_eq!(lapis.playhead, gold(lapis.dark));
            assert_eq!(lapis.loop_edge, gold(lapis.dark));
            // Slate itself has none of the three: its selections, readouts and loop are
            // its views' own.
            for c in [
                slate.selection_tint,
                slate.readout,
                slate.readout_soft,
                slate.loop_edge,
            ] {
                assert_eq!(c, Color32::TRANSPARENT);
            }
        }
        assert_eq!(slate_lapis_night_tokens().highlight, hex(0x7ea2f6));
        assert_eq!(slate_lapis_paper_tokens().highlight, hex(0x2443a8));
    }

    #[test]
    fn the_night_room_is_planes_a_glance_apart_in_the_lapis_s_hue() {
        let t = slate_lapis_night_tokens();
        // Darkest first: the gutter, the lanes, the panel, the bars and strips, the raised.
        let planes = [t.row_black, t.panel, t.toolbar, t.menu];
        for pair in planes.windows(2) {
            assert!(luminance(pair[0]) < luminance(pair[1]));
            let c = contrast(pair[0], pair[1]);
            assert!(c >= NIGHT_PLANE_STEP, "{:?} → {:?}: {c}", pair[0], pair[1]);
        }
        assert!(
            contrast(t.row_black, t.menu) >= 1.9,
            "the lanes under the raised"
        );
        assert!(luminance(t.ink) < luminance(t.row_black), "the gutter");
        assert!(luminance(t.row_black) < luminance(t.row_white));
        assert!(
            contrast(t.row_black, t.row_white) < NIGHT_PLANE_STEP,
            "one plane"
        );
        // A key's or a field's well reads under its bar, a meter's deeper still.
        assert!(contrast(t.well, t.toolbar) >= 1.4);
        assert!(luminance(t.meter_well) < luminance(t.well));
        // One surface for bars, strips and cards; one for what is raised.
        assert_eq!([t.strip, t.deck, t.panel_raised], [t.toolbar; 3]);
        assert_eq!([t.header_cell, t.strip_selected], [t.menu; 2]);
        assert_eq!(t.panel_light, t.panel);
        // The grid's three weights on the lanes, each told from the one before.
        let lines = [t.row_black, t.grid, t.grid_strong, t.grid_bar];
        for pair in lines.windows(2) {
            assert!(contrast(pair[0], pair[1]) >= 1.1, "{pair:?}");
        }
        // The room is the lapis's: every colour of it at the lapis's hue.
        for key in ROOM {
            let h = Hsl::of(field(&t, key));
            let off = ((h.h - NIGHT_HUE + 540.0) % 360.0 - 180.0).abs();
            let room = if h.l < 0.08 { 14.0 } else { 8.0 };
            assert!(off <= room, "{key}: hue {} is not the lapis's", h.h);
        }
        // What is read on it: the text on every plane, the secondary text and the labels'
        // ink on the panel and the bars.
        for bg in [t.row_black, t.panel, t.toolbar, t.menu] {
            assert!(contrast(t.text, bg) >= 7.0, "text on {bg:?}");
        }
        for bg in [t.panel, t.toolbar] {
            assert!(contrast(t.text_dim, bg) >= 4.5, "secondary on {bg:?}");
            assert!(contrast(t.placeholder, bg) >= 4.5, "labels on {bg:?}");
        }
        // The three inks stay three: each a step under the one before.
        assert!(luminance(t.text) > luminance(t.text_dim) + 0.2);
        assert!(luminance(t.text_dim) > luminance(t.placeholder) + 0.1);
        // The caps' metal and the knob's rim on a strip and a card.
        assert!(contrast(t.fcap_mid, t.strip) >= 3.0);
        assert!(contrast(t.knob_rim, t.deck) >= 3.0);
        assert!(contrast(t.menu_text_hover, t.menu_hover) >= 4.5);
        assert!(
            contrast(t.menu_hover, t.menu) >= 1.5,
            "a menu's hovered row"
        );
    }

    #[test]
    fn the_paper_room_is_planes_a_glance_apart_in_the_lapis_s_hue() {
        let t = slate_lapis_paper_tokens();
        // Lightest first: the lanes, the panel, the bars and strips, the wells.
        let planes = [t.row_black, t.panel, t.toolbar, t.well];
        for pair in planes.windows(2) {
            assert!(luminance(pair[0]) > luminance(pair[1]));
            let c = contrast(pair[0], pair[1]);
            assert!(c >= PAPER_PLANE_STEP, "{:?} → {:?}: {c}", pair[0], pair[1]);
        }
        assert!(
            contrast(t.row_black, t.well) >= 1.4,
            "the lanes over the wells"
        );
        // The sheets (menus, header cells, the fields' pills) and the gutter as white as
        // the lanes or whiter; the two lanes one plane.
        for c in [t.menu, t.header_cell, t.value_pill, t.ink] {
            assert!(luminance(c) >= luminance(t.row_black));
        }
        assert!(
            contrast(t.row_black, t.row_white) < PAPER_PLANE_STEP,
            "one plane"
        );
        assert_eq!([t.strip, t.deck, t.panel_raised], [t.toolbar; 3]);
        assert_eq!(t.panel_light, t.panel);
        // The grid's three weights on the lanes, each told from the one before.
        let lines = [t.row_black, t.grid, t.grid_strong, t.grid_bar];
        for pair in lines.windows(2) {
            assert!(contrast(pair[0], pair[1]) >= 1.05, "{pair:?}");
        }
        assert!(contrast(t.row_black, t.grid_bar) >= 1.4);
        for key in ROOM {
            let h = Hsl::of(field(&t, key));
            let off = ((h.h - PAPER_HUE + 540.0) % 360.0 - 180.0).abs();
            // Near white, 8-bit rounding moves the hue most.
            let room = if h.l > 0.95 { 14.0 } else { 8.0 };
            assert!(off <= room, "{key}: hue {} is not the lapis's", h.h);
        }
        // What is read on it: the text on every plane; the secondary text and the labels'
        // ink with room to spare on the panel and the bars (a thin glyph on a light ground
        // paints lighter than its ink: 5.5:1 as tokens measured 4.8-5.0:1 on the pictures).
        for bg in [t.row_black, t.panel, t.toolbar, t.well, t.menu] {
            assert!(contrast(t.text, bg) >= 7.0, "text on {bg:?}");
        }
        for bg in [t.panel, t.toolbar] {
            assert!(contrast(t.text_dim, bg) >= 5.5, "secondary on {bg:?}");
            assert!(contrast(t.placeholder, bg) >= 5.5, "labels on {bg:?}");
        }
        assert!(contrast(t.text_dim, t.well) >= 4.5, "secondary in a well");
        assert!(contrast(t.menu_text_hover, t.menu_hover) >= 4.5);
    }

    #[test]
    fn the_readouts_are_gold_and_read_on_the_bar_its_wells_and_the_panel() {
        for (lapis, _) in pairs() {
            for c in [lapis.readout, lapis.readout_soft] {
                let h = Hsl::of(c);
                assert!((35.0..=50.0).contains(&h.h), "{c:?} is not gold");
                for bg in [lapis.toolbar, lapis.well, lapis.panel] {
                    assert!(contrast(c, bg) >= 4.5, "{c:?} on {bg:?}");
                }
            }
            // The first reads stronger than the second.
            assert!(
                contrast(lapis.readout, lapis.toolbar)
                    > contrast(lapis.readout_soft, lapis.toolbar)
            );
        }
    }

    #[test]
    fn every_stronger_room_keeps_every_promise() {
        // The strengths the owner chooses from (round 40): more colour each, the same
        // luminance, every kit promise (ADR 0111: text 4.5:1, non-text 3:1).
        for gain in [1.7f32, 2.5, 2.8, 3.3, 4.0, 4.2, 5.5] {
            for dark in [true, false] {
                let theme = at_gain(dark, gain, "Lapis room");
                let t = theme.kit_tokens();
                let bad = t.legibility_failures();
                assert!(bad.is_empty(), "x{gain} dark {dark}: {bad:#?}");
                let slate = if dark {
                    slate_night_tokens()
                } else {
                    slate_paper_tokens()
                };
                for key in ROOM_FIELDS {
                    let (l, s) = (field(&t, key), field(&slate, key));
                    let (ll, ls) = (luminance(l), luminance(s));
                    assert!((ll - ls).abs() <= 0.006 + 0.01 * ls, "{key} x{gain}");
                }
            }
        }
    }

    #[test]
    fn lapis_keeps_every_promise_as_written() {
        for t in [slate_lapis_night_tokens(), slate_lapis_paper_tokens()] {
            let bad = t.legibility_failures();
            assert!(bad.is_empty(), "{bad:#?}");
        }
        // The theme resolves to exactly its colours, and to Slate's resolved shape.
        for (theme, tokens, slate) in [
            (
                slate_lapis_night(),
                slate_lapis_night_tokens(),
                crate::theme::slate_night(),
            ),
            (
                slate_lapis_paper(),
                slate_lapis_paper_tokens(),
                crate::theme::slate_paper(),
            ),
        ] {
            let got = theme.kit_tokens();
            assert!(differ(&got, &tokens).is_empty(), "{}", theme.name);
            let slate = slate.kit_tokens();
            assert_eq!(
                (
                    got.radius,
                    got.round,
                    got.depth,
                    got.density,
                    got.system.face
                ),
                (
                    slate.radius,
                    slate.round,
                    slate.depth,
                    slate.density,
                    slate.system.face
                ),
                "{}",
                theme.name
            );
        }
    }
}
